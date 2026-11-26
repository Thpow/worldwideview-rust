// Narrow Cesium primitive interop. Application state, stream semantics, and
// rendering decisions live in Rust/WASM; this file only owns Cesium objects.
Cesium.Ion.defaultAccessToken = "";

let viewer = null;
let points = null;
let billboards = null;
let labels = null;
const rendered = new Map();
const labelRendered = new Map();
const dotIconCache = new Map();
const colorCache = new Map();
const DEFAULT_BILLBOARD_SCALE = 0.7;
let selectionTrail = null;
let selectedKey = null;
let hoveredKey = null;
let frameCount = 0;
const R_WGS84_MIN = 6356752.0;
const R2 = R_WGS84_MIN * R_WGS84_MIN;
const STATIC_HORIZON_INTERVAL = 30;

function cachedColor(css, fallback = Cesium.Color.CYAN) {
  if (!css) return fallback;
  if (!colorCache.has(css)) colorCache.set(css, Cesium.Color.fromCssColorString(css));
  return colorCache.get(css);
}

function keyFor(entity) {
  return `${entity.pluginId}/${entity.id}`;
}

function defaultPointSize() {
  return window.matchMedia("(pointer: coarse)").matches ? 12 : 8;
}

function defaultDotIcon(color, outlineColor, outlineWidth, size) {
  const fill = color.toCssColorString();
  const stroke = outlineColor.toCssColorString();
  const key = `${fill}_${stroke}_${outlineWidth}_${size}`;
  if (!dotIconCache.has(key)) {
    const actualSize = size + outlineWidth * 2 + 4;
    const center = actualSize / 2;
    const radius = size / 2;
    const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${actualSize}" height="${actualSize}"><circle cx="${center}" cy="${center}" r="${radius}" fill="${fill}" stroke="${stroke}" stroke-width="${outlineWidth}"/></svg>`;
    dotIconCache.set(key, `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`);
  }
  return dotIconCache.get(key);
}

function effectiveOptions(render) {
  const options = { ...(render || {}) };
  if (!options.iconUrl && options.type !== "model") {
    const color = cachedColor(options.color);
    const outline = cachedColor(options.outlineColor, Cesium.Color.BLACK);
    const width = options.outlineWidth || 1;
    const size = options.size || defaultPointSize();
    options.iconUrl = defaultDotIcon(color, outline, width, size);
    options.iconScale = 1.0;
    options._isAutoSVG = true;
  }
  return options;
}

function removePrimitive(key) {
  const item = rendered.get(key);
  if (!item) return;
  if (item.kind === "billboard") billboards.remove(item.primitive);
  else points.remove(item.primitive);
  rendered.delete(key);
  const label = labelRendered.get(key);
  if (label) {
    labels.remove(label);
    labelRendered.delete(key);
  }
}

function applyPrimitiveHighlight(item, key) {
  if (!item || !item.primitive) return;
  const selected = key === selectedKey;
  const hovered = key === hoveredKey;
  if (item.kind === "billboard") {
    item.primitive.scale = selected ? item.baseScale * 1.4 : hovered ? item.baseScale * 1.2 : item.baseScale;
    item.primitive.color = selected
      ? Cesium.Color.fromCssColorString("#00fff7")
      : hovered
        ? Cesium.Color.YELLOW
        : item.baseColor;
  } else {
    item.primitive.pixelSize = selected ? item.baseSize * 2.0 : hovered ? item.baseSize * 1.5 : item.baseSize;
    item.primitive.outlineWidth = selected ? 3 : hovered ? 2 : item.baseOutlineWidth;
    item.primitive.outlineColor = selected
      ? Cesium.Color.fromCssColorString("#00fff7")
      : hovered
        ? Cesium.Color.YELLOW
        : item.baseOutlineColor;
    item.primitive.color = selected
      ? Cesium.Color.fromCssColorString("#00fff7")
      : hovered
        ? Cesium.Color.YELLOW
        : item.baseColor;
  }

  const showLabel = selected || hovered;
  let label = labelRendered.get(key);
  if (showLabel && !label && item.options?.labelText) {
    label = labels.add({
      position: item.primitive.position,
      text: item.options.labelText,
      font: item.options.labelFont || "12px Inter, sans-serif",
      fillColor: selected ? Cesium.Color.fromCssColorString("#00fff7") : Cesium.Color.WHITE,
      outlineColor: Cesium.Color.BLACK,
      outlineWidth: 2,
      verticalOrigin: Cesium.VerticalOrigin.BOTTOM,
      pixelOffset: new Cesium.Cartesian2(0, -12),
      show: true,
      id: { wwvKey: key, wwvEntity: item.entity },
      disableDepthTestDistance: Number.POSITIVE_INFINITY,
      translucencyByDistance: new Cesium.NearFarScalar(1e3, 1.0, 5e5, 0.0),
    });
    labelRendered.set(key, label);
  }
  if (label) {
    label.show = showLabel;
    label.fillColor = selected ? Cesium.Color.fromCssColorString("#00fff7") : Cesium.Color.WHITE;
  }
}

function refreshHighlights() {
  for (const [key, item] of rendered.entries()) applyPrimitiveHighlight(item, key);
  if (viewer) viewer.scene.requestRender();
}



const scratchDisplacement = new Cesium.Cartesian3();
const scratchNorth = new Cesium.Cartesian3();
const scratchEast = new Cesium.Cartesian3();
const scratchVelocity = new Cesium.Cartesian3();
const scratchSurfaceNormal = new Cesium.Cartesian3();
const scratchNorthPole = new Cesium.Cartesian3(0, 0, 1);

function resetMotion(item, position, entity) {
  item.basePosition = Cesium.Cartesian3.clone(position);
  item.posRef = Cesium.Cartesian3.clone(position);
  item.velocityVector = undefined;
  item.motionTimestamp = entity?.timestamp || null;
}

function extrapolatePrimitive(item, nowMs) {
  const entity = item.entity;
  if (!entity?.timestamp || !item.basePosition) return;
  const timestampMs = new Date(entity.timestamp).getTime();
  if (!Number.isFinite(timestampMs)) return;
  const dtSec = (nowMs - timestampMs) / 1000;
  if (Math.abs(dtSec) > 30) return;

  if (!entity.speed) {
    if (!Cesium.Cartesian3.equals(item.primitive.position, item.basePosition)) {
      item.primitive.position = item.basePosition;
      const label = labelRendered.get(item.key);
      if (label) label.position = item.basePosition;
    }
    return;
  }

  if (!item.velocityVector) {
    const headingRad = Cesium.Math.toRadians(entity.heading || 0);
    Cesium.Ellipsoid.WGS84.geodeticSurfaceNormal(item.basePosition, scratchSurfaceNormal);
    Cesium.Cartesian3.cross(scratchNorthPole, scratchSurfaceNormal, scratchNorth);
    Cesium.Cartesian3.cross(scratchSurfaceNormal, scratchNorth, scratchNorth);
    Cesium.Cartesian3.normalize(scratchNorth, scratchNorth);
    Cesium.Cartesian3.cross(scratchNorth, scratchSurfaceNormal, scratchEast);
    Cesium.Cartesian3.normalize(scratchEast, scratchEast);
    Cesium.Cartesian3.multiplyByScalar(scratchNorth, Math.cos(headingRad), scratchVelocity);
    Cesium.Cartesian3.multiplyByScalar(scratchEast, Math.sin(headingRad), scratchEast);
    Cesium.Cartesian3.add(scratchVelocity, scratchEast, scratchVelocity);
    Cesium.Cartesian3.multiplyByScalar(scratchVelocity, entity.speed, scratchVelocity);
    item.velocityVector = Cesium.Cartesian3.clone(scratchVelocity);
  }

  Cesium.Cartesian3.multiplyByScalar(item.velocityVector, dtSec, scratchDisplacement);
  Cesium.Cartesian3.add(item.basePosition, scratchDisplacement, item.posRef);
  item.primitive.position = item.posRef;
  const label = labelRendered.get(item.key);
  if (label) label.position = item.posRef;
}

function updateEntityAnimation() {
  if (!viewer || viewer.isDestroyed()) return;
  const nowMs = window.WwvWasmBridge?.isPlaybackMode?.()
    ? window.WwvWasmBridge?.currentTimeMillis?.() || Date.now()
    : Date.now();
  for (const item of rendered.values()) {
    if ((item.entity?.speed || 0) > 0) extrapolatePrimitive(item, nowMs);
  }
}

function updateHorizonCulling() {
  if (!viewer || viewer.isDestroyed()) return;
  frameCount += 1;
  const cameraPosition = viewer.camera.positionWC;
  const staticPass = frameCount % STATIC_HORIZON_INTERVAL === 0;
  for (const [key, item] of rendered.entries()) {
    const dynamic = (item.entity?.speed || 0) > 0;
    if (!dynamic && !staticPass) continue;
    const primitive = item.primitive;
    if (!primitive || primitive.isDestroyed?.()) continue;
    const shouldCull = !item.options?.disableManualHorizonCulling
      || primitive.disableDepthTestDistance === Number.POSITIVE_INFINITY;
    if (!shouldCull) continue;
    const occluded = Cesium.Cartesian3.dot(primitive.position, cameraPosition) <= R2;
    if (primitive.show !== !occluded) primitive.show = !occluded;
    const label = labelRendered.get(key);
    if (label) label.show = !occluded && (key === selectedKey || key === hoveredKey);
  }
}


function reportCamera() {
  if (!viewer || !window.WwvWasmBridge?.updateCamera) return;
  const cartographic = viewer.camera.positionCartographic;
  window.WwvWasmBridge.updateCamera(
    Cesium.Math.toDegrees(cartographic.latitude),
    Cesium.Math.toDegrees(cartographic.longitude),
    cartographic.height,
    Cesium.Math.toDegrees(viewer.camera.heading),
    Cesium.Math.toDegrees(viewer.camera.pitch),
    Cesium.Math.toDegrees(viewer.camera.roll),
  );
}

function pickedKey(picked) {
  const id = picked?.primitive?.id ?? picked?.id;
  return id && typeof id.wwvKey === "string" ? id.wwvKey : null;
}

function upsertPrimitive(row) {
  const entity = row.entity;
  if (!entity || !Number.isFinite(entity.latitude) || !Number.isFinite(entity.longitude)) return;
  const key = row.key || keyFor(entity);
  const options = effectiveOptions(row.render);
  const color = cachedColor(options.color);
  const outline = cachedColor(options.outlineColor, Cesium.Color.BLACK);
  const altitude = entity.altitude || 0;
  const position = Cesium.Cartesian3.fromDegrees(entity.longitude, entity.latitude, altitude);
  const isGroundBased = altitude < 100;
  const disableDepthTestDistance = isGroundBased
    ? Number.POSITIVE_INFINITY
    : options.disableDepthTestDistance;
  const ddc = options.distanceDisplayCondition
    ? new Cesium.DistanceDisplayCondition(options.distanceDisplayCondition.near, options.distanceDisplayCondition.far)
    : undefined;
  const useBillboard = Boolean(options.iconUrl);
  const kind = useBillboard ? "billboard" : "point";
  let item = rendered.get(key);

  if (item && item.kind !== kind) {
    removePrimitive(key);
    item = undefined;
  }

  if (!item) {
    const common = {
      position,
      show: true,
      scaleByDistance: new Cesium.NearFarScalar(1e6, 1.0, 2e7, 0.5),
      id: { wwvKey: key, wwvEntity: entity },
      disableDepthTestDistance,
      distanceDisplayCondition: ddc,
    };
    const primitive = useBillboard
      ? billboards.add({
          ...common,
          image: options.iconUrl,
          width: 32,
          height: 32,
          scale: options.iconScale ?? DEFAULT_BILLBOARD_SCALE,
          verticalOrigin: Cesium.VerticalOrigin.CENTER,
          horizontalOrigin: Cesium.HorizontalOrigin.CENTER,
          rotation: options.rotation ? -Cesium.Math.toRadians(options.rotation) : 0,
          color: options._isAutoSVG ? Cesium.Color.WHITE : color,
        })
      : points.add({
          ...common,
          pixelSize: options.size || defaultPointSize(),
          color,
          outlineColor: outline,
          outlineWidth: options.outlineWidth || 1,
        });
    item = {
      primitive,
      kind,
      baseColor: options._isAutoSVG ? Cesium.Color.WHITE : color,
      baseOutlineColor: outline,
      baseScale: options.iconScale ?? DEFAULT_BILLBOARD_SCALE,
      baseSize: options.size || defaultPointSize(),
      baseOutlineWidth: options.outlineWidth || 1,
      autoSvg: Boolean(options._isAutoSVG),
      entity,
      options,
      key,
    };
    rendered.set(key, item);
    resetMotion(item, position, entity);
  } else {
    const primitive = item.primitive;
    primitive.position = position;
    primitive.disableDepthTestDistance = disableDepthTestDistance;
    primitive.distanceDisplayCondition = ddc;
    if (kind === "billboard") {
      primitive.image = options.iconUrl;
      primitive.rotation = options.rotation ? -Cesium.Math.toRadians(options.rotation) : 0;
      primitive.scale = options.iconScale ?? DEFAULT_BILLBOARD_SCALE;
      primitive.color = options._isAutoSVG ? Cesium.Color.WHITE : color;
    } else {
      primitive.pixelSize = options.size || defaultPointSize();
      primitive.color = color;
      primitive.outlineColor = outline;
      primitive.outlineWidth = options.outlineWidth || 1;
    }
  }

  item.entity = entity;
  item.options = options;
  item.key = key;
  if (item.motionTimestamp !== entity.timestamp) resetMotion(item, position, entity);
  const activeLabel = labelRendered.get(key);
  if (activeLabel) {
    activeLabel.position = position;
    activeLabel.text = options.labelText || "";
  }
  applyPrimitiveHighlight(item, key);

  if (!options.labelText && activeLabel) {
    labels.remove(activeLabel);
    labelRendered.delete(key);
  }
}


function renderSelectionTrail(entity, behavior, key) {
  if (!viewer || viewer.isDestroyed()) return;
  if (selectionTrail) {
    viewer.entities.remove(selectionTrail);
    selectionTrail = null;
  }
  if (!entity || !behavior?.showTrail || entity.heading === undefined) return;
  const duration = behavior.trailDurationSec ?? 60;
  const step = behavior.trailStepSec ?? 5;
  const color = behavior.trailColor || "#00fff7";
  const altitude = (entity.altitude || 0) + 10;
  const speed = entity.speed ?? 200;
  const headingRad = Cesium.Math.toRadians(entity.heading);
  const positions = [];
  for (let t = duration; t >= 0; t -= step) {
    const dist = speed * t;
    const dLat = -Math.cos(headingRad) * dist / 111320;
    const dLon = -Math.sin(headingRad) * dist / (111320 * Math.cos(Cesium.Math.toRadians(entity.latitude)));
    positions.push(Cesium.Cartesian3.fromDegrees(entity.longitude + dLon, entity.latitude + dLat, altitude));
  }
  const item = rendered.get(key || keyFor(entity));
  if (item?.posRef) positions.push(Cesium.Cartesian3.clone(item.posRef));
  selectionTrail = viewer.entities.add({
    polyline: {
      positions,
      width: 2,
      material: new Cesium.PolylineDashMaterialProperty({
        color: Cesium.Color.fromCssColorString(color).withAlpha(0.6),
        dashLength: 16,
      }),
      depthFailMaterial: new Cesium.PolylineDashMaterialProperty({
        color: Cesium.Color.fromCssColorString(color).withAlpha(0.2),
        dashLength: 16,
      }),
    },
  });
}

window.WwvCesiumBridge = {
  renderSelectionTrail,
  initGlobe() {
    if (viewer) return;
    viewer = new Cesium.Viewer("cesiumContainer", {
      baseLayer: Cesium.ImageryLayer.fromProviderAsync(
        Cesium.TileMapServiceImageryProvider.fromUrl("/vendor/cesium/Assets/Textures/NaturalEarthII"),
      ),
      animation: false,
      timeline: false,
      baseLayerPicker: false,
      geocoder: false,
      homeButton: false,
      sceneModePicker: false,
      navigationHelpButton: false,
      fullscreenButton: false,
      infoBox: false,
      selectionIndicator: false,
    });
    viewer.scene.globe.enableLighting = false;
    points = viewer.scene.primitives.add(new Cesium.PointPrimitiveCollection());
    billboards = viewer.scene.primitives.add(new Cesium.BillboardCollection({ scene: viewer.scene }));
    labels = viewer.scene.primitives.add(new Cesium.LabelCollection({ scene: viewer.scene }));
    viewer.camera.flyTo({ destination: Cesium.Cartesian3.fromDegrees(-30, 25, 18_000_000), duration: 0 });
    viewer.scene.preRender.addEventListener(() => { updateEntityAnimation(); updateHorizonCulling(); });
    viewer.camera.moveEnd.addEventListener(reportCamera);
    setTimeout(reportCamera, 1000);
    const handler = new Cesium.ScreenSpaceEventHandler(viewer.scene.canvas);
    handler.setInputAction((movement) => {
      const key = pickedKey(viewer.scene.pick(movement.position));
      window.WwvWasmBridge?.selectEntity?.(key || "");
    }, Cesium.ScreenSpaceEventType.LEFT_CLICK);
    let lastHover = 0;
    handler.setInputAction((movement) => {
      const now = performance.now();
      if (now - lastHover < 80) return;
      lastHover = now;
      const key = pickedKey(viewer.scene.pick(movement.endPosition));
      if (key !== hoveredKey) {
        hoveredKey = key;
        refreshHighlights();
      }
    }, Cesium.ScreenSpaceEventType.MOUSE_MOVE);
  },
  syncEntities(rows) {
    if (!viewer || !Array.isArray(rows)) return;
    const current = new Set();
    for (const row of rows) {
      const key = row.key || keyFor(row.entity);
      current.add(key);
      upsertPrimitive(row);
    }
    for (const key of Array.from(rendered.keys())) {
      if (!current.has(key)) removePrimitive(key);
    }
    viewer.scene.requestRender();
  },
  upsertEntity(row) {
    if (!viewer) return;
    upsertPrimitive(row);
    viewer.scene.requestRender();
  },
  flyTo(lat, lng, alt, heading, pitch, duration) {
    if (!viewer || !Number.isFinite(lat) || !Number.isFinite(lng)) return;
    viewer.camera.flyTo({
      destination: Cesium.Cartesian3.fromDegrees(lng, lat, alt || 5_000_000),
      orientation: {
        heading: Number.isFinite(heading) ? Cesium.Math.toRadians(heading) : viewer.camera.heading,
        pitch: Number.isFinite(pitch) ? Cesium.Math.toRadians(pitch) : viewer.camera.pitch,
        roll: viewer.camera.roll,
      },
      duration: Number.isFinite(duration) ? duration : 1.8,
    });
  },
  setHighlight(nextSelectedKey, nextHoveredKey) {
    selectedKey = nextSelectedKey || null;
    hoveredKey = nextHoveredKey || null;
    refreshHighlights();
  },
  removeEntity(key) {
    if (!viewer) return;
    removePrimitive(key);
    viewer.scene.requestRender();
  },
  clearEntities() {
    if (!viewer) return;
    for (const key of Array.from(rendered.keys())) removePrimitive(key);
    viewer.scene.requestRender();
  },
};
