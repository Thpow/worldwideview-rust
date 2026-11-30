// Narrow Cesium primitive interop. Application state, stream semantics, and
// rendering decisions live in Rust/WASM; this file only owns Cesium objects.
Cesium.Ion.defaultAccessToken = "";

let viewer = null;
let points = null;
let billboards = null;
let labels = null;
let polylines = null;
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
const stacks = new Map();
const spiderOffsets = new Map();
const entityStackMembership = new Map();
const hubBillboards = new Map();
const clusterIconCache = new Map();
let expandedStackId = null;
let lastAnyExpandedForFade = null;
let lastAppliedGridSize = 0;
let lastRebuildMs = 0;
let lastClusterAltitude = 0;
const REBUILD_COOLDOWN_MS = 300;
const STACK_ANIM_DURATION_MS = 220;
const activeModels = new Map();
const loadingModels = new Set();
const MAX_MODELS = 30;
const MODEL_DISTANCE_M = 80000;
let modelLodFrameCount = 0;
const entityChunkProcessor = {
  currentRunId: 0,
  cancel() { this.currentRunId += 1; },
  processChunked(items, chunkSize, processFn) {
    this.currentRunId += 1;
    const runId = this.currentRunId;
    return new Promise((resolve, reject) => {
      if (!items || items.length === 0) {
        resolve(true);
        return;
      }
      let index = 0;
      const processNextChunk = () => {
        if (runId !== this.currentRunId) {
          resolve(false);
          return;
        }
        try {
          const chunk = items.slice(index, index + chunkSize);
          if (chunk.length) processFn(chunk);
          index += chunkSize;
        } catch (error) {
          reject(error);
          return;
        }
        if (index < items.length) window.requestAnimationFrame(processNextChunk);
        else resolve(true);
      };
      window.requestAnimationFrame(processNextChunk);
    });
  },
};


const hiResIconCache = new Map();
const hiResIconPending = new Map();
const hiResLoadQueue = [];
let hiResActiveLoads = 0;
const HIRES_MAX_CONCURRENT = 4;
const HIRES_ICON_INSET = 0.12;
const HIRES_BG_RADIUS_RATIO = 1.0;
const HIRES_DEFAULT_BG = "rgba(15, 23, 42, 0.55)";

function iconBaseSize() {
  return window.innerWidth <= 768 ? 32 : 48;
}

function drainHiResQueue() {
  while (hiResActiveLoads < HIRES_MAX_CONCURRENT && hiResLoadQueue.length > 0) {
    hiResActiveLoads += 1;
    hiResLoadQueue.shift()();
  }
}

function hiResIcon(srcUrl, bgColor = HIRES_DEFAULT_BG) {
  const baseSize = iconBaseSize();
  const key = `${srcUrl}::${bgColor}::${baseSize}`;
  if (hiResIconCache.has(key)) return Promise.resolve(hiResIconCache.get(key));
  if (hiResIconPending.has(key)) return hiResIconPending.get(key);
  const promise = new Promise((resolve) => {
    hiResLoadQueue.push(() => {
      const img = new Image();
      img.crossOrigin = "anonymous";
      img.onload = () => {
        const dpr = window.devicePixelRatio || 1;
        const pxSize = Math.round(baseSize * dpr);
        const canvas = document.createElement("canvas");
        canvas.width = pxSize;
        canvas.height = pxSize;
        const ctx = canvas.getContext("2d");
        const cx = pxSize / 2;
        ctx.beginPath();
        ctx.arc(cx, cx, cx * HIRES_BG_RADIUS_RATIO, 0, Math.PI * 2);
        ctx.fillStyle = bgColor;
        ctx.fill();
        const iconSize = Math.round(pxSize * (1 - HIRES_ICON_INSET * 2));
        const offset = Math.round(pxSize * HIRES_ICON_INSET);
        ctx.drawImage(img, offset, offset, iconSize, iconSize);
        const dataUrl = canvas.toDataURL("image/png");
        hiResIconCache.set(key, dataUrl);
        hiResIconPending.delete(key);
        hiResActiveLoads -= 1;
        drainHiResQueue();
        resolve(dataUrl);
      };
      img.onerror = () => {
        hiResIconPending.delete(key);
        hiResActiveLoads -= 1;
        drainHiResQueue();
        resolve(srcUrl);
      };
      img.src = srcUrl;
    });
    drainHiResQueue();
  });
  hiResIconPending.set(key, promise);
  return promise;
}

function hiResIconSync(srcUrl) {
  return hiResIconCache.get(`${srcUrl}::${HIRES_DEFAULT_BG}::${iconBaseSize()}`);
}

function isPrecomposedIcon(srcUrl) {
  return typeof srcUrl === "string" && srcUrl.startsWith("/icons/semantic/");
}

function applyHiResIcon(primitive, srcUrl) {
  if (isPrecomposedIcon(srcUrl)) {
    if (primitive.image !== srcUrl) primitive.image = srcUrl;
    return;
  }
  const resolved = hiResIconSync(srcUrl) ?? srcUrl;
  if (primitive.image !== resolved) primitive.image = resolved;
  if (resolved === srcUrl) {
    hiResIcon(srcUrl).then((url) => {
      if (primitive && !primitive.isDestroyed?.()) {
        primitive.image = url;
        viewer?.scene?.requestRender();
      }
    });
  }
}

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
  if (item.polylinePrimitive) {
    polylines?.remove(item.polylinePrimitive);
    item.polylinePrimitive = undefined;
    item.trailPositions = undefined;
  }
  const activeModel = activeModels.get(key);
  if (activeModel && viewer && !viewer.isDestroyed()) {
    try { viewer.scene.primitives.remove(activeModel.model); } catch {}
  }
  activeModels.delete(key);
}

function applyPrimitiveHighlight(item, key) {
  if (!item || !item.primitive) return;
  const selected = key === selectedKey;
  const hovered = key === hoveredKey;
  const anyExpanded = Array.from(stacks.values()).some((candidate) => candidate.state === "expanded" || candidate.state === "expanding");
  const itemStack = findStackByEntityKey(key);
  const inExpandedStack = Boolean(itemStack && (itemStack.state === "expanded" || itemStack.state === "expanding"));
  const faded = anyExpanded && !inExpandedStack;
  item.lastHighlightState = selected ? "selected" : hovered ? "hovered" : faded ? "faded" : undefined;
  const baseColor = item.baseIconTint || item.baseColor;
  const fadedColor = baseColor?.withAlpha ? baseColor.withAlpha(0.4 * baseColor.alpha) : baseColor;
  const fadedOutline = item.baseOutlineColor?.withAlpha ? item.baseOutlineColor.withAlpha(0.4 * item.baseOutlineColor.alpha) : item.baseOutlineColor;
  if (item.kind === "billboard") {
    item.primitive.scale = selected ? item.baseScale * 1.4 : hovered ? item.baseScale * 1.2 : item.baseScale;
    item.primitive.color = selected
      ? Cesium.Color.fromCssColorString("#00fff7")
      : hovered
        ? Cesium.Color.YELLOW
        : faded
          ? fadedColor
          : baseColor;
  } else {
    item.primitive.pixelSize = selected ? item.baseSize * 2.0 : hovered ? item.baseSize * 1.5 : item.baseSize;
    item.primitive.outlineWidth = selected ? 3 : hovered ? 2 : item.baseOutlineWidth;
    item.primitive.outlineColor = selected
      ? Cesium.Color.fromCssColorString("#00fff7")
      : hovered
        ? Cesium.Color.YELLOW
        : faded
          ? fadedOutline
          : item.baseOutlineColor;
    item.primitive.color = selected
      ? Cesium.Color.fromCssColorString("#00fff7")
      : hovered
        ? Cesium.Color.YELLOW
        : faded
          ? fadedColor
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

const SELECTION_BOX_SVG = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(`
<svg width="64" height="64" viewBox="0 0 64 64" xmlns="http://www.w3.org/2000/svg">
  <path d="M 20 2 L 2 2 L 2 20" fill="none" stroke="#00fff7" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>
  <path d="M 2 44 L 2 62 L 20 62" fill="none" stroke="#00fff7" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>
  <path d="M 44 2 L 62 2 L 62 20" fill="none" stroke="#00fff7" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>
  <path d="M 62 44 L 62 62 L 44 62" fill="none" stroke="#00fff7" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>
</svg>
`)}`;
let selectionAnchor = null;

function ensureSelectionAnchor() {
  if (selectionAnchor || !viewer || viewer.isDestroyed()) return selectionAnchor;
  selectionAnchor = viewer.entities.add({
    id: "__wwv_selection_anchor",
    point: { pixelSize: 0 },
    billboard: {
      image: SELECTION_BOX_SVG,
      width: 56,
      height: 56,
      show: false,
      disableDepthTestDistance: Number.POSITIVE_INFINITY,
    },
  });
  return selectionAnchor;
}

function updateSelectionAnchor() {
  const anchor = ensureSelectionAnchor();
  if (!anchor) return;
  const key = selectedKey;
  const item = key ? rendered.get(key) : null;
  const visible = Boolean(item?.posRef) && key !== cameraLockKey;
  if (anchor.billboard) anchor.billboard.show = visible;
  if (!key || !item?.posRef) return;
  const fallback = Cesium.Cartesian3.clone(item.posRef);
  anchor.position = new Cesium.CallbackProperty((time, result) => {
    const current = rendered.get(key)?.posRef || fallback;
    return Cesium.Cartesian3.clone(current, result);
  }, false);
  viewer?.scene?.requestRender?.();
}

function refreshHighlights() {
  for (const [key, item] of rendered.entries()) applyPrimitiveHighlight(item, key);
  for (const [key, active] of activeModels.entries()) {
    if (!active.model || active.model.isDestroyed?.()) continue;
    active.model.silhouetteSize = key === selectedKey ? 2 : key === hoveredKey ? 1 : 0;
  }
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
  if (!entity?.timestamp || entity.heading === undefined || !item.basePosition) return;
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
  if (item.promotedModel && !item.promotedModel.isDestroyed?.()) {
    item.promotedModel.modelMatrix = buildModelMatrix(
      item.posRef,
      entity.heading || 0,
      item.options?.modelScale || 1.0,
      item.options?.modelHeadingOffset || 0,
    );
  }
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
  window._wwvFrameCount = frameCount;
  const cameraPosition = viewer.camera.positionWC;
  const staticPass = frameCount % STATIC_HORIZON_INTERVAL === 0;
  for (const [key, item] of rendered.entries()) {
    const dynamic = (item.entity?.speed || 0) > 0;
    const interactive = key === selectedKey || key === hoveredKey;
    if (!dynamic && !staticPass && !interactive) continue;
    const primitive = item.primitive;
    if (!primitive || primitive.isDestroyed?.()) continue;
    const shouldCull = !item.options?.disableManualHorizonCulling
      || primitive.disableDepthTestDistance === Number.POSITIVE_INFINITY;
    if (!shouldCull) continue;
    const stackId = entityStackMembership.get(key);
    const hubPosition = stackId ? stacks.get(stackId)?.hubItem?.posRef : undefined;
    const targetPosition = hubPosition || item.posRef;
    if (targetPosition && primitive.position && !Cesium.Cartesian3.equals(primitive.position, targetPosition)) {
      primitive.position = targetPosition;
      const clusteredLabel = labelRendered.get(key);
      if (clusteredLabel) clusteredLabel.position = targetPosition;
    }
    const occluded = Cesium.Cartesian3.dot(primitive.position, cameraPosition) <= R2;
    item._occluded = occluded;
    const targetShow = !occluded && !item._modelPromoted;
    if (!entityStackMembership.has(key) && primitive.show !== targetShow) primitive.show = targetShow;
    const label = labelRendered.get(key);
    if (label) label.show = !occluded && (key === selectedKey || key === hoveredKey);
  }
}



function calculateGridSizeDegrees(altitude) {
  return Math.max(0.005, (altitude * 0.05) / 111320);
}

function coordKey(pluginId, lat, lon, gridSizeDegrees) {
  const gridLat = Math.round(lat / gridSizeDegrees) * gridSizeDegrees;
  const gridLon = Math.round(lon / gridSizeDegrees) * gridSizeDegrees;
  return `${pluginId}_${gridLat.toFixed(4)},${gridLon.toFixed(4)}`;
}

function computeGroups(gridSize) {
  const groups = new Map();
  const clusterDisabledCache = new Map();
  for (const item of rendered.values()) {
    if (item.options?.disableClustering || item.options?.clusterEnabled === false) continue;
    const pluginId = item.entity.pluginId;
    if (!clusterDisabledCache.has(pluginId)) {
      const managed = window.WwvPluginRuntime?.plugins?.get(pluginId);
      const plugin = managed?.instance || managed;
      clusterDisabledCache.set(pluginId, plugin?.getLayerConfig?.()?.clusterEnabled === false);
    }
    if (clusterDisabledCache.get(pluginId)) continue;
    const key = coordKey(pluginId, item.entity.latitude, item.entity.longitude, gridSize);
    if (!groups.has(key)) groups.set(key, []);
    groups.get(key).push(item);
  }
  return groups;
}

function countGroupedEntities(groups) {
  let count = 0;
  for (const items of groups.values()) if (items.length >= 2) count += items.length;
  return count;
}

function assignRingOffsets(stack) {
  const count = stack.children.length;
  let outerRadius = 0;
  const spacingScale = window.innerWidth <= 768 ? 0.7 : 1.0;
  if (count <= 18) {
    const circumference = count * (45 * spacingScale);
    const radius = Math.max(55 * spacingScale, circumference / (2 * Math.PI));
    outerRadius = radius;
    for (let i = 0; i < count; i++) {
      const angle = (2 * Math.PI * i) / count - Math.PI / 2;
      spiderOffsets.set(stack.children[i].key, {
        targetX: radius * Math.cos(angle),
        targetY: radius * Math.sin(angle),
        currentX: 0,
        currentY: 0,
      });
    }
  } else {
    const goldenAngle = Math.PI * (3 - Math.sqrt(5));
    for (let i = 0; i < count; i++) {
      const n = i + 1;
      const radius = (35 * spacingScale) * Math.sqrt(n);
      const angle = n * goldenAngle - Math.PI / 2;
      outerRadius = Math.max(outerRadius, radius);
      spiderOffsets.set(stack.children[i].key, {
        targetX: radius * Math.cos(angle),
        targetY: radius * Math.sin(angle),
        currentX: 0,
        currentY: 0,
      });
    }
  }
  stack.outerRadius = outerRadius;
}

function applyGroups(groups) {
  for (const key of Array.from(stacks.keys())) {
    if (!groups.has(key) || groups.get(key).length < 2) {
      const stack = stacks.get(key);
      for (const child of stack.children) entityStackMembership.delete(child.key);
      stacks.delete(key);
    }
  }
  for (const [key, items] of groups.entries()) {
    if (items.length < 2) continue;
    const existing = stacks.get(key);
    if (existing) {
      const changed = existing.children.length !== items.length
        || existing.children.some((child, index) => child.key !== items[index].key);
      existing.hubItem = items[0];
      existing.children = items;
      if (changed && (existing.state === "expanded" || existing.state === "expanding")) {
        existing.state = "collapsing";
        existing.stateStartMs = Date.now();
      }
      assignRingOffsets(existing);
    } else {
      const stack = { id: key, hubItem: items[0], children: items, state: "collapsed", stateStartMs: Date.now(), outerRadius: 0, enforcedHidden: false };
      assignRingOffsets(stack);
      stacks.set(key, stack);
    }
    for (const item of items) entityStackMembership.set(item.key, key);
  }
}

function rebuildStacks(force = false) {
  if (!viewer || viewer.isDestroyed()) return;
  const now = Date.now();
  if (!force && now - lastRebuildMs < REBUILD_COOLDOWN_MS) return;
  const altitude = viewer.camera?.positionCartographic?.height || 1000000;
  const gridSize = calculateGridSizeDegrees(altitude);
  const candidateGroups = computeGroups(gridSize);
  const candidateGrouped = countGroupedEntities(candidateGroups);
  if (stacks.size && lastAppliedGridSize > 0 && !force) {
    const gridRatio = Math.abs(gridSize - lastAppliedGridSize) / lastAppliedGridSize;
    if (gridRatio < 0.2) {
      const currentGrouped = countGroupedEntities(computeGroups(lastAppliedGridSize));
      if (candidateGrouped < currentGrouped) return;
    }
  }
  lastRebuildMs = now;
  lastAppliedGridSize = gridSize;
  applyGroups(candidateGroups);
}

function expandStack(stackId) {
  const stack = stacks.get(stackId);
  if (!stack || stack.state === "expanded" || stack.state === "expanding") return;
  stack.state = "expanding";
  stack.stateStartMs = Date.now();
}

function collapseStack(stackId) {
  const stack = stacks.get(stackId);
  if (!stack || stack.state === "collapsed" || stack.state === "collapsing") return;
  stack.state = "collapsing";
  stack.stateStartMs = Date.now();
}

function findStackByEntityKey(key) {
  const stackId = entityStackMembership.get(key);
  return stackId ? stacks.get(stackId) : undefined;
}

function getClusterIcon(count, cssColor) {
  const cacheKey = `${count}_${cssColor}`;
  if (clusterIconCache.has(cacheKey)) return clusterIconCache.get(cacheKey);
  const size = 36;
  const center = size / 2;
  const text = count > 99 ? "99+" : String(count);
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${size}" height="${size}"><circle cx="${center}" cy="${center}" r="14" fill="rgba(15,23,42,.95)" stroke="${cssColor}" stroke-width="2.5"/><text x="${center}" y="${center + 1}" font-family="Inter,sans-serif" font-size="14px" font-weight="bold" fill="#fff" text-anchor="middle" dominant-baseline="middle">${text}</text></svg>`;
  const url = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`;
  clusterIconCache.set(cacheKey, url);
  return url;
}

function manageHubBillboard(stack) {
  if (!billboards) return;
  let badge = hubBillboards.get(stack.id);
  const cssColor = stack.hubItem.baseColor?.toCssColorString?.() || "#ffffff";
  const expectedImage = getClusterIcon(stack.children.length, cssColor);
  const anyExpanded = Array.from(stacks.values()).some((candidate) => candidate.state === "expanded" || candidate.state === "expanding");
  const isExpanded = stack.state === "expanded" || stack.state === "expanding";
  const faded = anyExpanded && !isExpanded;
  const targetColor = faded ? new Cesium.Color(1, 1, 1, 0.18) : Cesium.Color.WHITE;
  const visible = !stack.hubItem._occluded;
  if (!badge || badge.isDestroyed?.()) {
    badge = billboards.add({
      position: stack.hubItem.posRef,
      image: expectedImage,
      color: targetColor,
      horizontalOrigin: Cesium.HorizontalOrigin.CENTER,
      verticalOrigin: Cesium.VerticalOrigin.CENTER,
      scaleByDistance: new Cesium.NearFarScalar(2e6, 1.0, 1.5e7, 0.5),
      show: visible,
      disableDepthTestDistance: stack.hubItem.options.disableDepthTestDistance ?? Number.POSITIVE_INFINITY,
      id: { wwvKey: stack.hubItem.key, wwvEntity: stack.hubItem.entity },
    });
    hubBillboards.set(stack.id, badge);
  } else {
    badge.position = stack.hubItem.posRef;
    if (badge.image !== expectedImage) badge.image = expectedImage;
    badge.color = targetColor;
    badge.show = visible;
    badge.disableDepthTestDistance = stack.hubItem.options.disableDepthTestDistance ?? Number.POSITIVE_INFINITY;
    badge.id = { wwvKey: stack.hubItem.key, wwvEntity: stack.hubItem.entity };
  }
}

function easeOut(t) { return 1 - Math.pow(1 - t, 3); }
function lerp(a, b, t) { return a + (b - a) * t; }

function tickStackAnimation() {
  const now = Date.now();
  for (const [stackId, badge] of Array.from(hubBillboards.entries())) {
    if (!stacks.has(stackId)) {
      billboards?.remove(badge);
      hubBillboards.delete(stackId);
    }
  }
  for (const stack of stacks.values()) {
    const elapsed = now - stack.stateStartMs;
    const t = Math.min(elapsed / STACK_ANIM_DURATION_MS, 1);
    if (stack.state === "expanding" && t >= 1) stack.state = "expanded";
    if (stack.state === "collapsing" && t >= 1) stack.state = "collapsed";
    if (stack.state === "collapsed") {
      if (!stack.enforcedHidden) {
        for (const child of stack.children) {
          if (child.primitive && !child.primitive.isDestroyed?.()) child.primitive.show = false;
          if (child.primitive?.pixelOffset) child.primitive.pixelOffset = new Cesium.Cartesian2(0, 0);
        }
        stack.enforcedHidden = true;
      }
    } else {
      stack.enforcedHidden = false;
      for (const child of stack.children) {
        const offset = spiderOffsets.get(child.key);
        const primitive = child.primitive;
        if (!offset || !primitive || primitive.isDestroyed?.()) continue;
        if (stack.state === "expanding") {
          offset.currentX = lerp(0, offset.targetX, easeOut(t));
          offset.currentY = lerp(0, offset.targetY, easeOut(t));
        } else if (stack.state === "collapsing") {
          offset.currentX = lerp(offset.targetX, 0, easeOut(t));
          offset.currentY = lerp(offset.targetY, 0, easeOut(t));
        } else {
          offset.currentX = offset.targetX;
          offset.currentY = offset.targetY;
        }
        if (primitive.pixelOffset !== undefined) primitive.pixelOffset = new Cesium.Cartesian2(offset.currentX, offset.currentY);
        const shouldShow = !child._occluded;
        if (primitive.show !== shouldShow) primitive.show = shouldShow;
      }
    }
    if (stack.children.length > 1) manageHubBillboard(stack);
  }
  const anyExpandedNow = Array.from(stacks.values()).some((stack) => stack.state === "expanded" || stack.state === "expanding");
  if (lastAnyExpandedForFade !== anyExpandedNow) {
    lastAnyExpandedForFade = anyExpandedNow;
    refreshHighlights();
  }
  return Array.from(stacks.values()).some((stack) => stack.state === "expanding" || stack.state === "collapsing");
}

function handleEntityClick(key) {
  const stack = key ? findStackByEntityKey(key) : null;
  if (stack && stack.children.length > 1) {
    if (stack.state === "collapsed" || stack.state === "collapsing") {
      expandStack(stack.id);
      if (expandedStackId && expandedStackId !== stack.id) collapseStack(expandedStackId);
      expandedStackId = stack.id;
    }
  } else if (expandedStackId) {
    collapseStack(expandedStackId);
    expandedStackId = null;
  }
  if (key) {
    hoveredKey = null;
    refreshHighlights();
    window.WwvWasmBridge?.hoverEntity?.("", 0, 0);
  }
  window.WwvWasmBridge?.selectEntity?.(key || "");
  viewer?.scene?.requestRender?.();
}



function buildModelMatrix(position, heading, scale, headingOffset = 0) {
  const hpr = new Cesium.HeadingPitchRoll(Cesium.Math.toRadians((heading || 0) + headingOffset), 0, 0);
  const matrix = Cesium.Transforms.headingPitchRollToFixedFrame(position, hpr, undefined, undefined, new Cesium.Matrix4());
  Cesium.Matrix4.multiplyByUniformScale(matrix, scale || 1.0, matrix);
  return matrix;
}

function updateModelLOD() {
  if (!viewer || viewer.isDestroyed()) return;
  const cameraPosition = viewer.camera.positionWC;
  const candidates = [];
  for (const [key, item] of rendered.entries()) {
    if (item.options?.type !== "model" || !item.options.modelUrl || !item.posRef) continue;
    const distance = Cesium.Cartesian3.distance(cameraPosition, item.posRef);
    if (distance < MODEL_DISTANCE_M) candidates.push({ key, item, distance });
  }
  candidates.sort((a, b) => a.distance - b.distance);
  const promoted = candidates.slice(0, MAX_MODELS);
  const promotedKeys = new Set(promoted.map((candidate) => candidate.key));

  for (const [key, active] of Array.from(activeModels.entries())) {
    if (!promotedKeys.has(key) || !rendered.has(key)) {
      try { viewer.scene.primitives.remove(active.model); } catch {}
      activeModels.delete(key);
      const item = rendered.get(key);
      if (item) {
        item._modelPromoted = false;
        item.promotedModel = undefined;
        if (item.primitive && !item.primitive.isDestroyed?.()) item.primitive.show = true;
      }
    }
  }

  for (const { key, item, distance } of promoted) {
    const heading = item.entity?.heading || 0;
    const scale = item.options.modelScale || 1.0;
    const offset = item.options.modelHeadingOffset || 0;
    const existing = activeModels.get(key);
    if (existing) {
      existing.model.modelMatrix = buildModelMatrix(item.posRef, heading, scale, offset);
      existing.distance = distance;
      item._modelPromoted = true;
      item.promotedModel = existing.model;
      if (item.primitive) item.primitive.show = false;
      continue;
    }
    if (loadingModels.has(key)) {
      item._modelPromoted = true;
      if (item.primitive) item.primitive.show = false;
      continue;
    }
    loadingModels.add(key);
    item._modelPromoted = true;
    if (item.primitive) item.primitive.show = false;
    Cesium.Model.fromGltfAsync({
      url: item.options.modelUrl,
      modelMatrix: buildModelMatrix(item.posRef, heading, scale, offset),
      minimumPixelSize: item.options.modelMinPixelSize ?? 24,
      maximumScale: 20000,
      color: item.options.color ? cachedColor(item.options.color) : undefined,
      silhouetteColor: Cesium.Color.CYAN,
      silhouetteSize: 0,
      id: { wwvKey: key, wwvEntity: item.entity },
    }).then((model) => {
      loadingModels.delete(key);
      const refreshed = rendered.get(key);
      if (!viewer || viewer.isDestroyed() || !refreshed || refreshed.options?.type !== "model") {
        return;
      }
      viewer.scene.primitives.add(model);
      activeModels.set(key, { model, entityId: key, distance });
      refreshed.promotedModel = model;
    }).catch((error) => {
      loadingModels.delete(key);
      console.warn(`[model-rendering] failed to load model for ${key}`, error);
      const refreshed = rendered.get(key);
      if (refreshed) {
        refreshed._modelPromoted = false;
        refreshed.promotedModel = undefined;
        if (refreshed.primitive && !refreshed.primitive.isDestroyed?.()) refreshed.primitive.show = true;
      }
    });
  }
}

function updateTrailRendering() {
  if (!viewer || viewer.isDestroyed() || !polylines) return;
  const now = Date.now();
  if (now - (updateTrailRendering.lastUpdateTime || 0) < 250) return;
  updateTrailRendering.lastUpdateTime = now;
  const maxDistSq = 250000000000;
  const cameraPos = viewer.camera.position;
  for (const item of rendered.values()) {
    const history = item.entity?.properties?.history;
    const trailOpts = item.options?.trailOptions;
    if (Array.isArray(history) && history.length > 0 && trailOpts) {
      const isSelected = item.lastHighlightState === "selected";
      const isHovered = item.lastHighlightState === "hovered";
      const shouldHighlight = isSelected || isHovered;
      const distSq = item.posRef ? Cesium.Cartesian3.distanceSquared(cameraPos, item.posRef) : Number.POSITIVE_INFINITY;
      const isClose = distSq < maxDistSq;
      if ((isClose || shouldHighlight) && item.posRef) {
        const tipCartographic = Cesium.Cartographic.fromCartesian(item.posRef);
        const altOffset = (item.entity.altitude || 0) + 10;
        const latestHistoryTs = history[history.length - 1]?.ts || 0;
        if (!item.trailPositions || item._lastHistoryTs !== latestHistoryTs) {
          try {
            item.trailPositions = history.map((point) => Cesium.Cartesian3.fromDegrees(
              point.lon || point.longitude || 0,
              point.lat || point.latitude || 0,
              altOffset,
              Cesium.Ellipsoid.WGS84,
            ));
            if (tipCartographic) {
              item.trailPositions.push(Cesium.Cartesian3.fromRadians(tipCartographic.longitude, tipCartographic.latitude, altOffset, Cesium.Ellipsoid.WGS84));
            } else {
              item.trailPositions.push(Cesium.Cartesian3.clone(item.posRef));
            }
            item._lastHistoryTs = latestHistoryTs;
          } catch (error) {
            console.warn("[trail-rendering] invalid history formatting", error);
            continue;
          }
        } else if (item.trailPositions.length > 0) {
          if (tipCartographic) {
            item.trailPositions[item.trailPositions.length - 1] = Cesium.Cartesian3.fromRadians(tipCartographic.longitude, tipCartographic.latitude, altOffset, Cesium.Ellipsoid.WGS84);
          } else {
            item.trailPositions[item.trailPositions.length - 1] = Cesium.Cartesian3.clone(item.posRef);
          }
        }
        if (item.polylinePrimitive) item.polylinePrimitive.positions = item.trailPositions;
        if (!item.polylinePrimitive) {
          const baseColor = cachedColor(trailOpts.color || item.options.color || "#0ef");
          let material;
          if (trailOpts.dashPattern === "dashed") material = Cesium.Material.fromType("PolylineDash", { color: baseColor });
          else if (trailOpts.opacityFade) material = Cesium.Material.fromType("PolylineGlow", { color: baseColor, glowPower: 0.1, taperPower: 1.0 });
          else material = Cesium.Material.fromType("Color", { color: baseColor.withAlpha(0.7) });
          item.polylinePrimitive = polylines.add({
            positions: item.trailPositions,
            width: trailOpts.width || 2,
            material,
            distanceDisplayCondition: new Cesium.DistanceDisplayCondition(0, 500000),
          });
        }
        if (item.polylinePrimitive) {
          const targetWidth = shouldHighlight ? (trailOpts.width || 2) * 2.5 : (trailOpts.width || 1);
          if (item.polylinePrimitive.width !== targetWidth) item.polylinePrimitive.width = targetWidth;
          if (shouldHighlight) item.polylinePrimitive.distanceDisplayCondition = undefined;
          else item.polylinePrimitive.distanceDisplayCondition = new Cesium.DistanceDisplayCondition(0, 500000);
        }
      } else if (item.polylinePrimitive) {
        polylines.remove(item.polylinePrimitive);
        item.polylinePrimitive = undefined;
      }
    } else if (item.polylinePrimitive) {
      polylines.remove(item.polylinePrimitive);
      item.polylinePrimitive = undefined;
      item.trailPositions = undefined;
    }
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

function pickedKeysAtPosition(position) {
  if (!viewer || viewer.isDestroyed()) return [];
  const keys = [];
  const addKey = (key) => {
    if (key && !keys.includes(key)) keys.push(key);
  };
  if (typeof viewer.scene.drillPick === "function") {
    const picks = viewer.scene.drillPick(position, 24) || [];
    for (const picked of picks) addKey(pickedKey(picked));
  }
  if (!keys.length) addKey(pickedKey(viewer.scene.pick(position)));
  return keys;
}

function pickedKeyAtPosition(position) {
  return pickedKeysAtPosition(position)[0] || null;
}

function worldToWindow(position) {
  const transforms = Cesium.SceneTransforms;
  const project = transforms?.worldToWindowCoordinates || transforms?.wgs84ToWindowCoordinates;
  return project ? project.call(transforms, viewer.scene, position) : null;
}

function screenCandidate(item, visible) {
  if (!item?.posRef || !item.primitive) return null;
  const screen = worldToWindow(item.posRef);
  if (!screen) return null;
  const offset = item.primitive.pixelOffset;
  return {
    key: item.key,
    x: screen.x + (offset?.x || 0),
    y: screen.y + (offset?.y || 0),
    visible,
  };
}

function findEntityKeyByScreenDistance(position) {
  const candidates = [];
  const stackedKeys = new Set();
  for (const stack of stacks.values()) {
    for (const child of stack.children) stackedKeys.add(child.key);
    if (stack.state === "collapsed" || stack.state === "collapsing") {
      const candidate = screenCandidate(stack.hubItem, !stack.hubItem._occluded);
      if (candidate) candidates.push(candidate);
      continue;
    }
    for (const child of stack.children) {
      const candidate = screenCandidate(child, !child._occluded && child.primitive?.show !== false);
      if (candidate) candidates.push(candidate);
    }
  }
  for (const item of rendered.values()) {
    if (stackedKeys.has(item.key)) continue;
    const candidate = screenCandidate(item, !item._occluded && item.primitive?.show !== false);
    if (candidate) candidates.push(candidate);
  }
  let nearest = null;
  let nearestSquared = 20 * 20;
  for (const candidate of candidates) {
    if (!candidate.visible) continue;
    const dx = candidate.x - position.x;
    const dy = candidate.y - position.y;
    const distanceSquared = dx * dx + dy * dy;
    if (distanceSquared < nearestSquared) {
      nearestSquared = distanceSquared;
      nearest = candidate.key;
    }
  }
  return nearest;
}

function pickEntityKey(position, allowProximity) {
  const key = pickedKeyAtPosition(position);
  if (key || !allowProximity) return key;
  return findEntityKeyByScreenDistance(position);
}

function upsertPrimitive(row) {
  const entity = row.entity;
  if (!entity || !Number.isFinite(entity.latitude) || !Number.isFinite(entity.longitude)) return;
  const key = row.key || keyFor(entity);
  const options = effectiveOptions(row.render);
  const color = cachedColor(options.color);
  const iconTint = options.iconColor ? cachedColor(options.iconColor) : color;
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
      show: false,
      scaleByDistance: new Cesium.NearFarScalar(1e6, 1.0, 2e7, 0.5),
      id: { wwvKey: key, wwvEntity: entity },
      disableDepthTestDistance,
      distanceDisplayCondition: ddc,
    };
    const primitive = useBillboard
      ? billboards.add({
          ...common,
          image: isPrecomposedIcon(options.iconUrl) ? options.iconUrl : (hiResIconSync(options.iconUrl) ?? options.iconUrl),
          width: iconBaseSize(),
          height: iconBaseSize(),
          scale: options.iconScale ?? DEFAULT_BILLBOARD_SCALE,
          verticalOrigin: Cesium.VerticalOrigin.CENTER,
          horizontalOrigin: Cesium.HorizontalOrigin.CENTER,
          rotation: options.rotation ? -Cesium.Math.toRadians(options.rotation) : 0,
          color: options._isAutoSVG ? Cesium.Color.WHITE : iconTint,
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
      baseColor: color,
      baseIconTint: options._isAutoSVG ? Cesium.Color.WHITE : iconTint,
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
    if (kind === "billboard") applyHiResIcon(primitive, options.iconUrl);
    resetMotion(item, position, entity);
  } else {
    const primitive = item.primitive;
    primitive.position = position;
    primitive.disableDepthTestDistance = disableDepthTestDistance;
    primitive.distanceDisplayCondition = ddc;
    if (kind === "billboard") {
      primitive.width = iconBaseSize();
      primitive.height = iconBaseSize();
      applyHiResIcon(primitive, options.iconUrl);
      primitive.rotation = options.rotation ? -Cesium.Math.toRadians(options.rotation) : 0;
      primitive.scale = options.iconScale ?? DEFAULT_BILLBOARD_SCALE;
      primitive.color = options._isAutoSVG ? Cesium.Color.WHITE : iconTint;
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
  resetMotion(item, position, entity);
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


const PIN_IMAGE = (() => {
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="40" height="52" viewBox="0 0 40 52"><path d="M20 0C8.954 0 0 8.954 0 20C0 34 20 52 20 52C20 52 40 34 40 20C40 8.954 31.046 0 20 0Z" fill="rgba(255,220,60,.95)"/><circle cx="20" cy="20" r="8" fill="rgba(0,0,0,.55)"/></svg>`;
  return `data:image/svg+xml;base64,${btoa(svg)}`;
})();
let searchPinEntity = null;
let searchPinFrame = null;
function cleanupSearchPin() {
  if (searchPinFrame !== null) cancelAnimationFrame(searchPinFrame);
  searchPinFrame = null;
  if (searchPinEntity && viewer && !viewer.isDestroyed()) viewer.entities.remove(searchPinEntity);
  searchPinEntity = null;
}
function easeOutBounce(t) {
  if (t < 1 / 2.75) return 7.5625 * t * t;
  if (t < 2 / 2.75) { t -= 1.5 / 2.75; return 7.5625 * t * t + 0.75; }
  if (t < 2.5 / 2.75) { t -= 2.25 / 2.75; return 7.5625 * t * t + 0.9375; }
  t -= 2.625 / 2.75;
  return 7.5625 * t * t + 0.984375;
}
function showSearchPin(lat, lon) {
  if (!viewer || viewer.isDestroyed()) return;
  cleanupSearchPin();
  const dropStart = -80;
  const dropDuration = 600;
  const totalDuration = 2500;
  searchPinEntity = viewer.entities.add({
    position: Cesium.Cartesian3.fromDegrees(lon, lat, 0),
    billboard: {
      image: PIN_IMAGE,
      width: 36,
      height: 48,
      verticalOrigin: Cesium.VerticalOrigin.BOTTOM,
      horizontalOrigin: Cesium.HorizontalOrigin.CENTER,
      pixelOffset: new Cesium.Cartesian2(0, dropStart),
      color: Cesium.Color.WHITE,
      heightReference: Cesium.HeightReference.CLAMP_TO_GROUND,
      disableDepthTestDistance: Number.POSITIVE_INFINITY,
    },
  });
  const entity = searchPinEntity;
  const start = performance.now();
  const animate = (now) => {
    if (!entity.billboard || viewer.isDestroyed()) return;
    const elapsed = now - start;
    if (elapsed < dropDuration) {
      const t = elapsed / dropDuration;
      entity.billboard.pixelOffset = new Cesium.Cartesian2(0, easeOutBounce(t) * -dropStart + dropStart);
    } else if (elapsed < totalDuration - 600) {
      entity.billboard.pixelOffset = new Cesium.Cartesian2(0, 0);
    } else if (elapsed < totalDuration) {
      const fade = (elapsed - (totalDuration - 600)) / 600;
      entity.billboard.pixelOffset = new Cesium.Cartesian2(0, 0);
      entity.billboard.color = Cesium.Color.WHITE.withAlpha(1 - fade);
    } else {
      cleanupSearchPin();
      return;
    }
    searchPinFrame = requestAnimationFrame(animate);
  };
  searchPinFrame = requestAnimationFrame(animate);
}
function cameraGoTo(lat, lon, alt, distanceOpt, maxPitchOpt, headingOpt) {
  if (!viewer || viewer.isDestroyed() || !Number.isFinite(lat) || !Number.isFinite(lon)) return;
  setTimeout(() => {
    if (!viewer || viewer.isDestroyed()) return;
    const targetPosition = Cesium.Cartesian3.fromDegrees(lon, lat, alt || 0);
    const cameraPosition = viewer.camera.positionWC;
    const direction = Cesium.Cartesian3.subtract(targetPosition, cameraPosition, new Cesium.Cartesian3());
    Cesium.Cartesian3.normalize(direction, direction);
    const targetLocalUp = Cesium.Ellipsoid.WGS84.geodeticSurfaceNormal(targetPosition, new Cesium.Cartesian3());
    const pitchDot = Cesium.Cartesian3.dot(direction, targetLocalUp);
    let pitch = Math.asin(pitchDot);
    const maxPitch = Cesium.Math.toRadians(Number.isFinite(maxPitchOpt) ? maxPitchOpt : -30);
    if (pitch > maxPitch) {
      pitch = maxPitch;
      const vertical = Cesium.Cartesian3.multiplyByScalar(targetLocalUp, pitchDot, new Cesium.Cartesian3());
      const horizontal = Cesium.Cartesian3.subtract(direction, vertical, new Cesium.Cartesian3());
      if (Cesium.Cartesian3.magnitude(horizontal) > 0.0001) {
        Cesium.Cartesian3.normalize(horizontal, horizontal);
        const newHorizontal = Cesium.Cartesian3.multiplyByScalar(horizontal, Math.cos(pitch), new Cesium.Cartesian3());
        const newVertical = Cesium.Cartesian3.multiplyByScalar(targetLocalUp, Math.sin(pitch), new Cesium.Cartesian3());
        Cesium.Cartesian3.add(newHorizontal, newVertical, direction);
        Cesium.Cartesian3.normalize(direction, direction);
      }
    }
    const viewDistance = Number.isFinite(distanceOpt) ? distanceOpt : Math.max(10000, (alt || 0) * 2 + 20000);
    let destination;
    let orientation;
    if (Number.isFinite(headingOpt)) {
      const heading = Cesium.Math.toRadians(headingOpt);
      const x = Math.cos(pitch) * Math.sin(heading);
      const y = Math.cos(pitch) * Math.cos(heading);
      const z = Math.sin(pitch);
      const offsetEnu = new Cesium.Cartesian3(-x * viewDistance, -y * viewDistance, -z * viewDistance);
      const transform = Cesium.Transforms.eastNorthUpToFixedFrame(targetPosition);
      const offset = Cesium.Matrix4.multiplyByPointAsVector(transform, offsetEnu, new Cesium.Cartesian3());
      destination = Cesium.Cartesian3.add(targetPosition, offset, new Cesium.Cartesian3());
      orientation = { heading, pitch, roll: 0 };
    } else {
      const offset = Cesium.Cartesian3.multiplyByScalar(direction, -viewDistance, new Cesium.Cartesian3());
      destination = Cesium.Cartesian3.add(targetPosition, offset, new Cesium.Cartesian3());
      const localUp = Cesium.Ellipsoid.WGS84.geodeticSurfaceNormal(destination, new Cesium.Cartesian3());
      const right = Cesium.Cartesian3.cross(direction, localUp, new Cesium.Cartesian3());
      Cesium.Cartesian3.normalize(right, right);
      const up = Cesium.Cartesian3.cross(right, direction, new Cesium.Cartesian3());
      Cesium.Cartesian3.normalize(up, up);
      orientation = { direction, up };
    }
    let finalDestination = destination;
    let finalOrientation = orientation;
    if (!Cesium.Matrix4.equals(viewer.camera.transform, Cesium.Matrix4.IDENTITY)) {
      const inverse = Cesium.Matrix4.inverseTransformation(viewer.camera.transform, new Cesium.Matrix4());
      finalDestination = Cesium.Matrix4.multiplyByPoint(inverse, destination, new Cesium.Cartesian3());
      if (orientation?.direction) {
        finalOrientation = {
          direction: Cesium.Matrix4.multiplyByPointAsVector(inverse, orientation.direction, new Cesium.Cartesian3()),
          up: Cesium.Matrix4.multiplyByPointAsVector(inverse, orientation.up, new Cesium.Cartesian3()),
        };
      }
    }
    viewer.camera.flyTo({
      destination: finalDestination,
      orientation: finalOrientation,
      duration: 2,
      easingFunction: Cesium.EasingFunction.QUINTIC_IN_OUT,
      complete: () => showSearchPin(lat, lon),
    });
  }, 50);
}
function cameraFaceTowards(lat, lon, alt) {
  if (!viewer || viewer.isDestroyed() || !Number.isFinite(lat) || !Number.isFinite(lon)) return;
  const target = Cesium.Cartesian3.fromDegrees(lon, lat, alt || 0);
  const offset = Cesium.Cartesian3.subtract(viewer.camera.positionWC, target, new Cesium.Cartesian3());
  viewer.camera.lookAt(target, offset);
  viewer.camera.lookAtTransform(Cesium.Matrix4.IDENTITY);
}

function cameraFlyToBbox(west, south, east, north) {
  if (!viewer || viewer.isDestroyed()) return;
  setTimeout(() => {
    if (!viewer || viewer.isDestroyed()) return;
    viewer.camera.flyTo({
      destination: Cesium.Rectangle.fromDegrees(west, south, east, north),
      duration: 1.5,
      easingFunction: Cesium.EasingFunction.QUINTIC_IN_OUT,
    });
  }, 50);
}


let currentImageryLayer = null;
let osmBuildingsTileset = null;
let osmBuildingsLoadAttempted = false;
let weatherImageryLayer = null;
let activeImageryLayerId = null;
let activeWeatherOverlay;
let terrainConfigured = false;
let imageryApplyGeneration = 0;

function createOsmProvider() {
  return new Cesium.UrlTemplateImageryProvider({
    url: "https://{s}.tile.openstreetmap.org/{z}/{x}/{y}.png",
    subdomains: ["a", "b", "c"],
  });
}

function createGoogleProvider(lyrs) {
  return new Cesium.UrlTemplateImageryProvider({
    url: `https://mt{s}.google.com/vt/lyrs=${lyrs}&hl=en&x={x}&y={y}&z={z}`,
    subdomains: ["0", "1", "2", "3"],
  });
}

async function createIonFallbackProvider(ionAssetId, googleLyrs) {
  try {
    return createGoogleProvider(googleLyrs);
  } catch (googleError) {
    console.warn("[imagery] Google tiles unavailable; trying Cesium ion", googleError);
  }
  try {
    return await Cesium.IonImageryProvider.fromAssetId(ionAssetId);
  } catch (ionError) {
    console.warn("[imagery] ion imagery unavailable; falling back to OSM", ionError);
  }
  return createOsmProvider();
}

async function createBingProvider(mapStyle, ionAssetId, googleLyrs) {
  const bingKey = window.WWV_BING_MAPS_CONFIG?.key;
  if (bingKey) {
    return Cesium.BingMapsImageryProvider.fromUrl("https://dev.virtualearth.net", {
      key: bingKey,
      mapStyle,
      culture: window.WWV_BING_MAPS_CONFIG?.culture || "en-US",
    });
  }
  return createIonFallbackProvider(ionAssetId, googleLyrs);
}

async function createImageryProvider(layerId) {
  switch (layerId) {
    case "bing-aerial":
      return createBingProvider(Cesium.BingMapsStyle.AERIAL, 2, "s");
    case "bing-labels":
      return createBingProvider(Cesium.BingMapsStyle.AERIAL_WITH_LABELS, 3, "y");
    case "bing-road":
      return createBingProvider(Cesium.BingMapsStyle.ROAD, 4, "m");
    case "osm":
      return createOsmProvider();
    case "arcgis-world":
      return Cesium.ArcGisMapServerImageryProvider.fromUrl("https://services.arcgisonline.com/ArcGIS/rest/services/World_Imagery/MapServer");
    case "blue-marble":
      return createIonFallbackProvider(3845, "s");
    default:
      return createOsmProvider();
  }
}

function applyGraphicsConfig(config) {
  viewer.scene.debugShowFramesPerSecond = Boolean(config.showFps);
  viewer.resolutionScale = config.resolutionScale || 1.0;
  viewer.scene.postProcessStages.fxaa.enabled = config.antiAliasing === "fxaa";
  switch (config.antiAliasing) {
    case "msaa2x": viewer.scene.msaaSamples = 2; break;
    case "msaa4x": viewer.scene.msaaSamples = 4; break;
    case "msaa8x": viewer.scene.msaaSamples = 8; break;
    default: viewer.scene.msaaSamples = 1;
  }
  viewer.shadowMap.enabled = Boolean(config.shadowsEnabled);
  viewer.scene.globe.enableLighting = Boolean(config.enableLighting);
  const primitives = viewer.scene.primitives;
  for (let index = 0; index < primitives.length; index += 1) {
    const primitive = primitives.get(index);
    if (primitive?.maximumScreenSpaceError !== undefined) {
      primitive.maximumScreenSpaceError = config.maxScreenSpaceError || 32;
    }
  }
}

async function updateBaseImagery(activeLayerId, generation) {
  try {
    const provider = await createImageryProvider(activeLayerId);
    if (!viewer || viewer.isDestroyed() || generation !== imageryApplyGeneration) return;
    const nextLayer = new Cesium.ImageryLayer(provider);
    if (currentImageryLayer) viewer.imageryLayers.remove(currentImageryLayer);
    else if (viewer.imageryLayers.length > 0) viewer.imageryLayers.remove(viewer.imageryLayers.get(0));
    viewer.imageryLayers.add(nextLayer, 0);
    currentImageryLayer = nextLayer;
    activeImageryLayerId = activeLayerId;
  } catch (error) {
    console.warn("[imagery] failed to load imagery layer", activeLayerId, error);
    try {
      const fallbackLayer = new Cesium.ImageryLayer(createOsmProvider());
      if (!viewer || viewer.isDestroyed() || generation !== imageryApplyGeneration) return;
      if (currentImageryLayer) viewer.imageryLayers.remove(currentImageryLayer);
      viewer.imageryLayers.add(fallbackLayer, 0);
      currentImageryLayer = fallbackLayer;
      activeImageryLayerId = "osm";
    } catch (fallbackError) {
      console.warn("[imagery] OSM fallback failed", fallbackError);
    }
  }
  viewer?.scene?.requestRender?.();
}

function updateSceneMode(sceneMode) {
  const targetMode = sceneMode === 1
    ? Cesium.SceneMode.COLUMBUS_VIEW
    : sceneMode === 2
      ? Cesium.SceneMode.SCENE2D
      : Cesium.SceneMode.SCENE3D;
  if (viewer.scene.mode === targetMode) return;
  if (targetMode === Cesium.SceneMode.SCENE2D) viewer.scene.morphTo2D(1.0);
  else if (targetMode === Cesium.SceneMode.COLUMBUS_VIEW) viewer.scene.morphToColumbusView(1.0);
  else viewer.scene.morphTo3D(1.0);
}

function updateOsmBuildings(shouldShow) {
  if (shouldShow && !osmBuildingsTileset) {
    if (osmBuildingsLoadAttempted) return;
    osmBuildingsLoadAttempted = true;
    Cesium.createOsmBuildingsAsync().then((tileset) => {
      if (!viewer || viewer.isDestroyed()) {
        tileset.destroy();
        return;
      }
      tileset._wwvOsmBuildings = true;
      tileset.maximumScreenSpaceError = 16;
      tileset.style = new Cesium.Cesium3DTileStyle({ color: "color('#E0DDD5')" });
      viewer.scene.primitives.add(tileset);
      osmBuildingsTileset = tileset;
      viewer.scene.requestRender();
    }).catch((error) => console.warn("[imagery] failed to load OSM buildings", error));
  } else if (!shouldShow && osmBuildingsTileset) {
    viewer.scene.primitives.remove(osmBuildingsTileset);
    osmBuildingsTileset = null;
    osmBuildingsLoadAttempted = false;
    viewer.scene.requestRender();
  }
}

function updateWeatherOverlay(overlay) {
  if (activeWeatherOverlay === overlay) return;
  activeWeatherOverlay = overlay;
  if (weatherImageryLayer) {
    viewer.imageryLayers.remove(weatherImageryLayer);
    weatherImageryLayer = null;
  }
  if (overlay) {
    weatherImageryLayer = new Cesium.ImageryLayer(
      new Cesium.UrlTemplateImageryProvider({ url: `/api/weather/tile/{z}/{x}/{y}?layer=${overlay}` }),
      { alpha: 0.6 },
    );
    viewer.imageryLayers.add(weatherImageryLayer);
  }
  viewer.scene.requestRender();
}

function applyMapConfig(config) {
  if (!viewer || viewer.isDestroyed() || !config) return;
  imageryApplyGeneration += 1;
  const generation = imageryApplyGeneration;
  applyGraphicsConfig(config);
  updateSceneMode(config.sceneMode || 3);
  const activeLayerId = config.fallbackLayerId || config.baseLayerId || "bing-aerial";
  const isGoogle3D = activeLayerId === "google-3d";
  let googleTileset = null;
  for (let index = 0; index < viewer.scene.primitives.length; index += 1) {
    const primitive = viewer.scene.primitives.get(index);
    if (primitive instanceof Cesium.Cesium3DTileset && !primitive._wwvOsmBuildings) {
      googleTileset = primitive;
      break;
    }
  }
  if (isGoogle3D && !googleTileset) {
    if (config.fallbackLayerId !== "bing-aerial") {
      setTimeout(() => window.WwvWasmBridge?.setMapFallback?.("bing-aerial"), 0);
    }
    return;
  }
  if (googleTileset) googleTileset.show = isGoogle3D;
  viewer.scene.globe.show = !isGoogle3D;
  if (isGoogle3D) {
    if (currentImageryLayer) {
      viewer.imageryLayers.remove(currentImageryLayer);
      currentImageryLayer = null;
      activeImageryLayerId = null;
    }
  } else {
    if (activeImageryLayerId !== activeLayerId || !currentImageryLayer) updateBaseImagery(activeLayerId, generation);
  }
  const is3DMode = (config.sceneMode || 3) === 3;
  if (!isGoogle3D && is3DMode && !terrainConfigured) {
    viewer.scene.setTerrain(new Cesium.Terrain(Promise.resolve(new Cesium.EllipsoidTerrainProvider())));
    terrainConfigured = true;
  }
  updateOsmBuildings(Boolean(config.showOsmBuildings) && !isGoogle3D && is3DMode);
  updateWeatherOverlay(config.weatherOverlay || null);
  viewer.scene.requestRender();
}

let cameraLockListener = null;
let cameraLockFirstFrame = true;
let cameraLockTargetZoomDistance = null;
let cameraLockKey = null;

function clearCameraLock() {
  if (cameraLockListener) {
    cameraLockListener();
    cameraLockListener = null;
  }
  cameraLockKey = null;
  if (viewer && !viewer.isDestroyed()) viewer.camera.lookAtTransform(Cesium.Matrix4.IDENTITY);
  updateSelectionAnchor();
}

function setCameraLock(key) {
  if (!viewer || viewer.isDestroyed()) return;
  clearCameraLock();
  if (!key || !rendered.has(key)) return;
  cameraLockKey = key;
  updateSelectionAnchor();
  cameraLockFirstFrame = true;
  cameraLockTargetZoomDistance = null;
  viewer.trackedEntity = undefined;
  cameraLockListener = viewer.scene.preRender.addEventListener(() => {
    const item = rendered.get(cameraLockKey);
    if (!item?.posRef || !viewer || viewer.isDestroyed()) return;
    const heading = item.entity?.heading || 0;
    const hpr = new Cesium.HeadingPitchRoll(Cesium.Math.toRadians(heading), 0, 0);
    const transform = Cesium.Transforms.headingPitchRollToFixedFrame(item.posRef, hpr);
    if (cameraLockFirstFrame) {
      const inverse = Cesium.Matrix4.inverseTransformation(transform, new Cesium.Matrix4());
      const localPosition = Cesium.Matrix4.multiplyByPoint(inverse, viewer.camera.positionWC, new Cesium.Cartesian3());
      const localDirection = Cesium.Cartesian3.normalize(Cesium.Cartesian3.negate(localPosition, new Cesium.Cartesian3()), new Cesium.Cartesian3());
      let right = Cesium.Cartesian3.cross(localDirection, Cesium.Cartesian3.UNIT_Z, new Cesium.Cartesian3());
      if (Cesium.Cartesian3.magnitudeSquared(right) < Cesium.Math.EPSILON6) right = Cesium.Cartesian3.UNIT_Y;
      else Cesium.Cartesian3.normalize(right, right);
      const localUp = Cesium.Cartesian3.normalize(Cesium.Cartesian3.cross(right, localDirection, new Cesium.Cartesian3()), new Cesium.Cartesian3());
      viewer.camera.lookAtTransform(transform);
      Cesium.Cartesian3.clone(localPosition, viewer.camera.position);
      Cesium.Cartesian3.clone(localDirection, viewer.camera.direction);
      Cesium.Cartesian3.clone(localUp, viewer.camera.up);
      Cesium.Cartesian3.cross(localDirection, localUp, viewer.camera.right);
      cameraLockTargetZoomDistance = 150;
      cameraLockFirstFrame = false;
      return;
    }
    const offset = Cesium.Cartesian3.clone(viewer.camera.position);
    const direction = Cesium.Cartesian3.clone(viewer.camera.direction);
    const up = Cesium.Cartesian3.clone(viewer.camera.up);
    if (cameraLockTargetZoomDistance !== null) {
      const currentDistance = Cesium.Cartesian3.magnitude(offset);
      if (Math.abs(currentDistance - cameraLockTargetZoomDistance) > 1.0) {
        const nextDistance = currentDistance + (cameraLockTargetZoomDistance - currentDistance) * 0.20;
        Cesium.Cartesian3.normalize(offset, offset);
        Cesium.Cartesian3.multiplyByScalar(offset, nextDistance, offset);
      } else {
        cameraLockTargetZoomDistance = null;
      }
    }
    viewer.camera.lookAtTransform(transform);
    Cesium.Cartesian3.clone(offset, viewer.camera.position);
    Cesium.Cartesian3.clone(direction, viewer.camera.direction);
    Cesium.Cartesian3.clone(up, viewer.camera.up);
    Cesium.Cartesian3.cross(direction, up, viewer.camera.right);
  });
}



/* Direct translation of upstream useSatelliteFrustum: selected satellites get a
   moving downward sensor-footprint cone. */
let satelliteFrustumEntity = null;
const SATELLITE_FRUSTUM_FOV_DEG = 60;

function removeSatelliteFrustum() {
  if (satelliteFrustumEntity && viewer && !viewer.isDestroyed()) {
    viewer.entities.remove(satelliteFrustumEntity);
  }
  satelliteFrustumEntity = null;
}

function updateSatelliteFrustum() {
  if (!viewer || viewer.isDestroyed()) return;
  const item = selectedKey ? rendered.get(selectedKey) : null;
  const entity = item?.entity;
  if (!entity || (entity.pluginId !== "satellite" && entity.pluginId !== "surveillance-satellites")) {
    removeSatelliteFrustum();
    viewer.scene.requestRender();
    return;
  }
  removeSatelliteFrustum();
  const altitude = entity.altitude || 400000;
  const radius = Math.tan(Cesium.Math.toRadians(SATELLITE_FRUSTUM_FOV_DEG / 2)) * altitude;
  const fallbackPosition = () => Cesium.Cartesian3.fromDegrees(entity.longitude, entity.latitude, altitude);
  const basePosition = () => item?.posRef || fallbackPosition();
  const colorHex = entity.pluginId === "surveillance-satellites" ? "#ef4444" : "#00fff7";
  satelliteFrustumEntity = viewer.entities.add({
    id: `satellite-frustum-${entity.id}`,
    position: new Cesium.CallbackPositionProperty(() => {
      const base = basePosition();
      const magnitude = Cesium.Cartesian3.magnitude(base);
      if (magnitude === 0) return base;
      const scale = (magnitude - altitude / 2) / magnitude;
      return Cesium.Cartesian3.multiplyByScalar(base, scale, new Cesium.Cartesian3());
    }, false),
    orientation: new Cesium.CallbackProperty(() => {
      const enuMatrix = Cesium.Transforms.eastNorthUpToFixedFrame(basePosition());
      return Cesium.Quaternion.fromRotationMatrix(Cesium.Matrix4.getMatrix3(enuMatrix, new Cesium.Matrix3()));
    }, false),
    cylinder: {
      length: altitude,
      topRadius: 0.0,
      bottomRadius: radius,
      material: Cesium.Color.fromCssColorString(colorHex).withAlpha(0.15),
      outline: true,
      outlineColor: Cesium.Color.fromCssColorString(colorHex).withAlpha(0.4),
      slices: 32,
    },
  });
  viewer.scene.requestRender();
}

/* Direct translation of upstream frustumGeometry.ts + FrustumRenderer.ts. */
const FRUSTUM_DEFAULTS = { alt: 8, pitchDeg: -10, hFovDeg: 50, vFovDeg: 35, rangeMtrs: 200 };
const FRUSTUM_DEG2RAD = Math.PI / 180;
const FRUSTUM_EARTH_RADIUS = 6371000;
const frustumLines = new Map();

function frustumNumber(value, fallback) {
  if (typeof value === "number" && !Number.isNaN(value)) return value;
  if (typeof value === "string") {
    const parsed = parseFloat(value);
    if (!Number.isNaN(parsed)) return parsed;
  }
  return fallback;
}

function frustumCardinalToHeading(direction) {
  const map = {
    n: 0, north: 0, nb: 0, northbound: 0,
    ne: 45, northeast: 45, neb: 45,
    e: 90, east: 90, eb: 90, eastbound: 90,
    se: 135, southeast: 135, seb: 135,
    s: 180, south: 180, sb: 180, southbound: 180,
    sw: 225, southwest: 225, swb: 225,
    w: 270, west: 270, wb: 270, westbound: 270,
    nw: 315, northwest: 315, nwb: 315,
  };
  return map[String(direction || "").trim().toLowerCase()];
}

function frustumHeading(entity) {
  const properties = entity.properties || {};
  if (typeof properties.heading === "number") return properties.heading;
  if (typeof properties.azimuth === "number") return properties.azimuth;
  if (typeof properties.heading === "string") {
    return parseFloat(properties.heading) || frustumCardinalToHeading(properties.heading);
  }
  if (typeof properties.direction === "string") return frustumCardinalToHeading(properties.direction);
  return entity.heading;
}

function frustumDestination(latDeg, lonDeg, distMetres, bearingRad) {
  const lat1 = latDeg * FRUSTUM_DEG2RAD;
  const lon1 = lonDeg * FRUSTUM_DEG2RAD;
  const angularDist = distMetres / FRUSTUM_EARTH_RADIUS;
  const sinLat1 = Math.sin(lat1);
  const cosLat1 = Math.cos(lat1);
  const sinD = Math.sin(angularDist);
  const cosD = Math.cos(angularDist);
  const lat2 = Math.asin(sinLat1 * cosD + cosLat1 * sinD * Math.cos(bearingRad));
  const lon2 = lon1 + Math.atan2(
    Math.sin(bearingRad) * sinD * cosLat1,
    cosD - sinLat1 * Math.sin(lat2),
  );
  return { lat: lat2 / FRUSTUM_DEG2RAD, lon: lon2 / FRUSTUM_DEG2RAD };
}

function frustumProjectCorner(latDeg, lonDeg, altM, headingRad, pitchRad, hOffRad, vOffRad, range) {
  const bearing = headingRad + hOffRad;
  const elevation = pitchRad + vOffRad;
  const groundDist = range * Math.cos(elevation);
  const altDelta = range * Math.sin(elevation);
  const dest = frustumDestination(latDeg, lonDeg, Math.abs(groundDist), bearing);
  return { lat: dest.lat, lon: dest.lon, alt: Math.max(0, altM + altDelta) };
}

function computeFrustumEdges(entity, headingDeg) {
  const properties = entity.properties || {};
  const lat = entity.latitude;
  const lon = entity.longitude;
  const alt = frustumNumber(properties.altitude, frustumNumber(properties.alt, FRUSTUM_DEFAULTS.alt));
  const pitchDeg = frustumNumber(properties.pitch, FRUSTUM_DEFAULTS.pitchDeg);
  const hFovDeg = frustumNumber(properties.fov, frustumNumber(properties.hFov, FRUSTUM_DEFAULTS.hFovDeg));
  const vFovDeg = frustumNumber(properties.vFov, FRUSTUM_DEFAULTS.vFovDeg);
  const rangeMtrs = frustumNumber(properties.range, FRUSTUM_DEFAULTS.rangeMtrs);
  const halfH = (hFovDeg / 2) * FRUSTUM_DEG2RAD;
  const halfV = (vFovDeg / 2) * FRUSTUM_DEG2RAD;
  const heading = headingDeg * FRUSTUM_DEG2RAD;
  const pitch = pitchDeg * FRUSTUM_DEG2RAD;
  const corners = [[-halfH, halfV], [halfH, halfV], [-halfH, -halfV], [halfH, -halfV]];
  const [topLeft, topRight, bottomLeft, bottomRight] = corners.map(([hOff, vOff]) =>
    frustumProjectCorner(lat, lon, alt, heading, pitch, hOff, vOff, rangeMtrs));
  return { apex: { lat, lon, alt }, topLeft, topRight, bottomLeft, bottomRight };
}

function frustumPositions(from, to) {
  return [
    Cesium.Cartesian3.fromDegrees(from.lon, from.lat, from.alt),
    Cesium.Cartesian3.fromDegrees(to.lon, to.lat, to.alt),
  ];
}

function addFrustumEdge(parentId, from, to) {
  return viewer.entities.add({
    id: `frustum-${parentId}-${Math.random().toString(36).slice(2, 8)}`,
    polyline: {
      positions: frustumPositions(from, to),
      width: 2,
      material: new Cesium.PolylineGlowMaterialProperty({
        glowPower: 0.15,
        color: Cesium.Color.fromCssColorString("#00ccff").withAlpha(0.6),
      }),
      clampToGround: false,
    },
  });
}

function removeFrustum(key) {
  const lines = frustumLines.get(key);
  if (!lines || !viewer || viewer.isDestroyed()) return;
  for (const line of lines) viewer.entities.remove(line);
  frustumLines.delete(key);
}

function syncFrustums(rows, prune = true) {
  if (!viewer || viewer.isDestroyed()) return;
  const active = new Set();
  for (const row of rows || []) {
    const entity = row.entity || row;
    if (!entity || entity.pluginId !== "camera") continue;
    const heading = frustumHeading(entity);
    if (heading === undefined || !Number.isFinite(entity.latitude) || !Number.isFinite(entity.longitude)) continue;
    const key = row.key || keyFor(entity);
    active.add(key);
    const edges = computeFrustumEdges(entity, heading);
    const corners = [edges.topLeft, edges.topRight, edges.bottomLeft, edges.bottomRight];
    if (!frustumLines.has(key)) {
      frustumLines.set(key, corners.map((corner) => addFrustumEdge(key, edges.apex, corner)));
    } else {
      const lines = frustumLines.get(key);
      for (let i = 0; i < 4; i += 1) {
        lines[i].polyline.positions = frustumPositions(edges.apex, corners[i]);
      }
    }
  }
  if (!prune) return;
  for (const key of Array.from(frustumLines.keys())) {
    if (!active.has(key)) removeFrustum(key);
  }
}

function clearFrustums() {
  for (const key of Array.from(frustumLines.keys())) removeFrustum(key);
}

window.WwvCesiumBridge = {
  getViewer() { return viewer; },
  renderSelectionTrail,
  setCameraLock,
  applyMapConfig,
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
    viewer.scene.requestRenderMode = true;
    viewer.scene.maximumRenderTimeChange = 0.5;
    viewer.scene.globe.depthTestAgainstTerrain = true;
    viewer.scene.globe.enableLighting = false;
    const sscc = viewer.scene.screenSpaceCameraController;
    sscc.tiltEventTypes = [
      Cesium.CameraEventType.MIDDLE_DRAG,
      Cesium.CameraEventType.RIGHT_DRAG,
      Cesium.CameraEventType.PINCH,
      { eventType: Cesium.CameraEventType.LEFT_DRAG, modifier: Cesium.KeyboardEventModifier.CTRL },
      { eventType: Cesium.CameraEventType.RIGHT_DRAG, modifier: Cesium.KeyboardEventModifier.CTRL },
    ];
    sscc.zoomEventTypes = [Cesium.CameraEventType.WHEEL, Cesium.CameraEventType.PINCH];
    if ("ontouchstart" in window || navigator.maxTouchPoints > 0) {
      sscc._zoomFactor = 5;
      sscc._translateFactor = 2;
      sscc._tiltFactor = 50;
    }
    viewer.scene.renderError.addEventListener((scene, error) => {
      console.error("[Cesium Render Error]", error);
    });
    points = viewer.scene.primitives.add(new Cesium.PointPrimitiveCollection());
    billboards = viewer.scene.primitives.add(new Cesium.BillboardCollection({ scene: viewer.scene }));
    labels = viewer.scene.primitives.add(new Cesium.LabelCollection({ scene: viewer.scene }));
    polylines = viewer.scene.primitives.add(new Cesium.PolylineCollection());
    viewer.camera.setView({ destination: Cesium.Cartesian3.fromDegrees(0, 20, 10_000_000), orientation: { heading: 0, pitch: Cesium.Math.toRadians(-85), roll: 0 } });
    viewer.camera.percentageChanged = 0.005;
    viewer.camera.changed.addEventListener(reportCamera);
    let globeReadyFired = false;
    const fireGlobeReady = () => {
      if (globeReadyFired) return;
      globeReadyFired = true;
      if (!viewer.isDestroyed()) {
        viewer.camera.setView({ destination: Cesium.Cartesian3.fromDegrees(0, 20, 60_000_000), orientation: { heading: 0, pitch: Cesium.Math.toRadians(-85), roll: 0 } });
      }
      window.WwvWasmBridge?.globeReady?.();
    };
    const globalTileTimeout = setTimeout(() => {
      console.warn("[GlobeView] Global tile-init timeout (15s) — forcing globe ready.");
      fireGlobeReady();
    }, 15000);
    setTimeout(() => { void (async () => {
      let googleLoaded = false;
      try {
        const envKey = window.WWV_GOOGLE_MAPS_CONFIG?.key || "";
        const userGoogleKey = window.localStorage?.getItem("wwv_key_google_maps") || "";
        const activeKey = userGoogleKey.length >= 20 ? userGoogleKey : envKey;
        if (activeKey && activeKey.length >= 20) {
          Cesium.GoogleMaps.defaultApiKey = activeKey;
          try {
            const tileset = await Cesium.createGooglePhotorealistic3DTileset({
              onlyUsingWithGoogleGeocoder: true,
              enableCollision: true,
            });
            if (viewer.isDestroyed()) {
              clearTimeout(globalTileTimeout);
              return;
            }
            tileset.maximumScreenSpaceError = 32;
            tileset.maximumMemoryUsage = 2048;
            viewer.scene.primitives.add(tileset);
            const removeListener = tileset.initialTilesLoaded.addEventListener(() => {
              window.WwvWasmBridge?.setMapBaseLayer?.("google-3d");
              clearTimeout(globalTileTimeout);
              fireGlobeReady();
              removeListener();
            });
            googleLoaded = true;
          } catch (error) {
            console.error("[GlobeView] Failed to initialize Google 3D Tiles:", error);
          }
        }
        if (!googleLoaded) {
          window.WwvWasmBridge?.setMapFallbackIfBaseLayer?.("google-3d", "osm");
          clearTimeout(globalTileTimeout);
          fireGlobeReady();
        }
      } catch (error) {
        console.error("[GlobeView] Unexpected error during early globe init:", error);
        fireGlobeReady();
      }
    })(); }, 0);
    let fpsFrames = 0;
    let fpsLastTime = performance.now();
    viewer.scene.postRender.addEventListener(() => {
      fpsFrames++;
      const now = performance.now();
      if (now - fpsLastTime >= 1000) {
        window.WwvWasmBridge?.updateFps?.(Math.round((fpsFrames * 1000) / (now - fpsLastTime)));
        fpsFrames = 0;
        fpsLastTime = now;
      }
    });
    viewer.scene.preRender.addEventListener(() => { updateEntityAnimation(); updateHorizonCulling(); updateTrailRendering(); if (tickStackAnimation()) viewer.scene.requestRender(); });
    viewer.scene.preUpdate.addEventListener(() => { if (++modelLodFrameCount % 10 === 0) updateModelLOD(); });
    lastClusterAltitude = Math.max(0, viewer.camera?.positionCartographic?.height || 0);
    viewer.scene.preUpdate.addEventListener(() => {
      if (viewer.isDestroyed() || !viewer.camera) return;
      let altitude = 0;
      if (viewer.camera.positionCartographic) altitude = Math.max(0, viewer.camera.positionCartographic.height);
      else if (viewer.camera.positionWC) altitude = Math.max(0, Math.sqrt(Cesium.Cartesian3.magnitudeSquared(viewer.camera.positionWC)) - R_WGS84_MIN);
      if (Math.abs(altitude - lastClusterAltitude) / Math.max(lastClusterAltitude, 1) > 0.15) {
        lastClusterAltitude = altitude;
        rebuildStacks(false);
        viewer.scene.requestRender();
      }
    });
    viewer.camera.moveEnd.addEventListener(() => { reportCamera(); });
    setTimeout(reportCamera, 1000);
    const handler = new Cesium.ScreenSpaceEventHandler(viewer.scene.canvas);
    handler.setInputAction((movement) => {
      const overlappingKeys = pickedKeysAtPosition(movement.position);
      let key = overlappingKeys[0] || null;
      if (overlappingKeys.length > 1 && selectedKey) {
        const selectedIndex = overlappingKeys.indexOf(selectedKey);
        if (selectedIndex >= 0) key = overlappingKeys[(selectedIndex + 1) % overlappingKeys.length];
      }
      if (!key) key = findEntityKeyByScreenDistance(movement.position);
      handleEntityClick(key || "");
    }, Cesium.ScreenSpaceEventType.LEFT_CLICK);
    let hoverRequestId = 0;
    let hoverTimeout = null;
    let isDragging = false;
    viewer.camera.moveStart.addEventListener(() => { isDragging = true; });
    viewer.camera.moveEnd.addEventListener(() => { isDragging = false; });
    handler.setInputAction((movement) => {
      const pos = { x: movement.endPosition.x, y: movement.endPosition.y };
      if (hoveredKey) window.WwvWasmBridge?.hoverEntity?.(hoveredKey, pos.x, pos.y);
      if (viewer.scene.mode === Cesium.SceneMode.MORPHING || isDragging) return;
      hoverRequestId += 1;
      const requestId = hoverRequestId;
      clearTimeout(hoverTimeout);
      hoverTimeout = setTimeout(() => {
        if (requestId !== hoverRequestId || isDragging || viewer.isDestroyed()) return;
        const key = pickEntityKey(pos, false);
        if (key !== hoveredKey) {
          hoveredKey = key;
          viewer.scene.canvas.style.cursor = key ? "pointer" : "default";
          refreshHighlights();
          window.WwvWasmBridge?.hoverEntity?.(key || "", pos.x, pos.y);
          viewer.scene.requestRender();
        }
      }, 60);
    }, Cesium.ScreenSpaceEventType.MOUSE_MOVE);
  },
  syncEntities(rows) {
    if (!viewer || !Array.isArray(rows)) return;
    const finishSync = (current) => {
      for (const key of Array.from(rendered.keys())) {
        if (!current.has(key)) removePrimitive(key);
      }
      rebuildStacks(true);
      tickStackAnimation();
      syncFrustums(rows);
      viewer.scene.requestRender();
    };
    const current = new Set(rows.map((row) => row.key || keyFor(row.entity)));
    if (rows.length <= 500) {
      entityChunkProcessor.cancel();
      for (const row of rows) upsertPrimitive(row);
      finishSync(current);
      return;
    }
    entityChunkProcessor.processChunked(rows, 500, (chunk) => {
      for (const row of chunk) upsertPrimitive(row);
      viewer.scene.requestRender();
    }).then((completed) => {
      if (completed && viewer && !viewer.isDestroyed()) finishSync(current);
    }).catch((error) => console.warn("[entity-rendering] chunked sync failed", error));
  },
  upsertEntity(row) {
    if (!viewer) return;
    entityChunkProcessor.cancel();
    upsertPrimitive(row);
    syncFrustums([row], false);
    viewer.scene.requestRender();
  },
  cameraGoTo(lat, lon, alt, distance, maxPitch, heading) {
    cameraGoTo(lat, lon, alt, distance, maxPitch, heading);
  },
  cameraFaceTowards(lat, lon, alt) {
    cameraFaceTowards(lat, lon, alt);
  },
  flyToBbox(west, south, east, north) {
    cameraFlyToBbox(west, south, east, north);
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
    updateSelectionAnchor();
    updateSatelliteFrustum();
  },
  removeEntity(key) {
    if (!viewer) return;
    removePrimitive(key);
    viewer.scene.requestRender();
  },
  clearEntities() {
    if (!viewer) return;
    for (const key of Array.from(rendered.keys())) removePrimitive(key);
    for (const active of activeModels.values()) {
      try { viewer.scene.primitives.remove(active.model); } catch {}
    }
    activeModels.clear();
    loadingModels.clear();
    for (const badge of hubBillboards.values()) billboards?.remove(badge);
    hubBillboards.clear();
    stacks.clear();
    spiderOffsets.clear();
    entityStackMembership.clear();
    expandedStackId = null;
    clearFrustums();
    removeSatelliteFrustum();
    viewer.scene.requestRender();
  },
};


/* Direct translation of upstream useBorders.ts: batch all country wall
   geometry into asynchronous primitives and retain one label collection. */
let wwvBordersEnabled = false;
let wwvBordersData = null;
let wwvBordersBuilding = false;

function wwvApplyBordersVisibility() {
  if (!wwvBordersData) return;
  wwvBordersData.primitives.forEach((primitive) => { primitive.show = wwvBordersEnabled; });
  for (let i = 0; i < wwvBordersData.labels.length; i += 1) {
    wwvBordersData.labels.get(i).show = wwvBordersEnabled;
  }
  if (window.WwvCesiumBridge?.getViewer?.()) window.WwvCesiumBridge.getViewer().scene.requestRender();
}

async function wwvBuildBorders() {
  if (wwvBordersBuilding || wwvBordersData || !window.WwvCesiumBridge?.getViewer?.() || !window.Cesium) return;
  wwvBordersBuilding = true;
  const viewer = window.WwvCesiumBridge.getViewer();
  const Cesium = window.Cesium;
  const labels = new Cesium.LabelCollection({ scene: viewer.scene });
  viewer.scene.primitives.add(labels);
  const primitives = [];
  try {
    const dataSource = new Cesium.GeoJsonDataSource("borders_temp");
    await dataSource.load("/borders.geojson");
    if (viewer.isDestroyed()) return;
    const entities = dataSource.entities.values;
    const now = Cesium.JulianDate.now();
    const instances = [];
    let lastYield = performance.now();
    for (const entity of entities) {
      if (performance.now() - lastYield > 8) {
        await new Promise((resolve) => setTimeout(resolve, 0));
        if (viewer.isDestroyed()) return;
        lastYield = performance.now();
      }
      const props = entity.properties ? entity.properties.getValue(now) : undefined;
      const name = (props && (props.sovereignt || props.admin || props.name)) || "";
      let positions;
      if (entity.polygon) {
        const hierarchy = entity.polygon.hierarchy && entity.polygon.hierarchy.getValue(now);
        if (hierarchy) positions = hierarchy.positions;
      } else if (entity.polyline) {
        positions = entity.polyline.positions && entity.polyline.positions.getValue(now);
      }
      if (!positions || positions.length === 0) continue;
      if (entity.polygon && !Cesium.Cartesian3.equals(positions[0], positions[positions.length - 1])) {
        positions = positions.concat([positions[0]]);
      }
      instances.push(new Cesium.GeometryInstance({
        geometry: new Cesium.WallGeometry({
          positions,
          minimumHeights: new Array(positions.length).fill(-10000),
          maximumHeights: new Array(positions.length).fill(100000),
        }),
        attributes: {
          color: Cesium.ColorGeometryInstanceAttribute.fromColor(Cesium.Color.WHITE),
        },
      }));
      if (name) {
        let sumLat = 0;
        let sumLon = 0;
        for (const position of positions) {
          const carto = Cesium.Cartographic.fromCartesian(position);
          sumLat += carto.latitude;
          sumLon += carto.longitude;
        }
        labels.add({
          position: Cesium.Cartesian3.fromRadians(sumLon / positions.length, sumLat / positions.length, 100000),
          text: name,
          font: "bold 20px sans-serif",
          fillColor: Cesium.Color.WHITE,
          outlineColor: Cesium.Color.BLACK,
          outlineWidth: 3,
          style: Cesium.LabelStyle.FILL_AND_OUTLINE,
          verticalOrigin: Cesium.VerticalOrigin.CENTER,
          horizontalOrigin: Cesium.HorizontalOrigin.CENTER,
          heightReference: Cesium.HeightReference.NONE,
          pixelOffset: new Cesium.Cartesian2(0, 0),
          disableDepthTestDistance: Number.POSITIVE_INFINITY,
          scaleByDistance: new Cesium.NearFarScalar(1.5e5, 1.5, 8.0e6, 0.0),
          show: wwvBordersEnabled,
        });
      }
    }
    const batchSize = 25;
    for (let i = 0; i < instances.length; i += batchSize) {
      const primitive = new Cesium.Primitive({
        geometryInstances: instances.slice(i, i + batchSize),
        appearance: new Cesium.MaterialAppearance({
          material: Cesium.Material.fromType("Color", { color: Cesium.Color.RED.withAlpha(0.15) }),
          translucent: true,
          closed: false,
        }),
        asynchronous: true,
        show: wwvBordersEnabled,
      });
      viewer.scene.primitives.add(primitive);
      primitives.push(primitive);
      await new Promise((resolve) => setTimeout(resolve, 5));
      if (viewer.isDestroyed()) return;
    }
    wwvBordersData = { primitives, labels };
    wwvApplyBordersVisibility();
  } catch (error) {
    console.warn("[useBorders] Failed to compile low-level 3D borders", error);
    primitives.forEach((primitive) => {
      if (viewer.scene.primitives.contains(primitive)) viewer.scene.primitives.remove(primitive);
    });
    if (viewer.scene.primitives.contains(labels)) viewer.scene.primitives.remove(labels);
  } finally {
    wwvBordersBuilding = false;
  }
}

window.WwvSetBordersEnabled = function(enabled) {
  wwvBordersEnabled = Boolean(enabled);
  if (wwvBordersData) {
    wwvApplyBordersVisibility();
  } else if (wwvBordersEnabled) {
    wwvBuildBorders();
  }
};

window.WwvCesiumBridge.setBordersEnabled = window.WwvSetBordersEnabled;
