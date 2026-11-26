// Narrow Cesium interop surface. Application state and stream logic live in Rust/WASM.
Cesium.Ion.defaultAccessToken = "";

let viewer = null;
const rendered = new Map();

function colorFromCss(css, fallback) {
  try { return Cesium.Color.fromCssColorString(css); } catch { return fallback; }
}

function keyFor(entity) {
  return `${entity.pluginId}/${entity.id}`;
}

function makeOptions(entity) {
  const render = entity.render || {};
  const color = colorFromCss(render.color || "#ffffff", Cesium.Color.WHITE);
  const altitude = entity.altitude ?? 0;
  const position = Cesium.Cartesian3.fromDegrees(entity.longitude, entity.latitude, Math.max(0, altitude));
  const label = entity.label || entity.id;
  return {
    id: keyFor(entity),
    position,
    point: {
      pixelSize: render.pixelSize || 8,
      color,
      outlineColor: Cesium.Color.BLACK.withAlpha(0.65),
      outlineWidth: 1,
      disableDepthTestDistance: Number.POSITIVE_INFINITY,
    },
    label: {
      text: label,
      font: "11px JetBrains Mono, monospace",
      fillColor: Cesium.Color.WHITE,
      outlineColor: Cesium.Color.BLACK,
      outlineWidth: 3,
      style: Cesium.LabelStyle.FILL_AND_OUTLINE,
      pixelOffset: new Cesium.Cartesian2(0, -18),
      distanceDisplayCondition: new Cesium.DistanceDisplayCondition(0, 8_000_000),
      disableDepthTestDistance: Number.POSITIVE_INFINITY,
    },
  };
}

window.WwvCesiumBridge = {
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
    viewer.camera.flyTo({ destination: Cesium.Cartesian3.fromDegrees(-30, 25, 18_000_000), duration: 0 });
  },
  upsertEntity(entity) {
    if (!viewer) return;
    const key = keyFor(entity);
    const options = makeOptions(entity);
    const existing = rendered.get(key);
    if (existing) {
      existing.position = options.position;
      existing.point.pixelSize = options.point.pixelSize;
      existing.point.color = options.point.color;
      existing.label.text = options.label.text;
      return;
    }
    rendered.set(key, viewer.entities.add(options));
  },
  removeEntity(key) {
    if (!viewer || !rendered.has(key)) return;
    viewer.entities.remove(rendered.get(key));
    rendered.delete(key);
  },
  clearEntities() {
    if (!viewer) return;
    for (const entity of rendered.values()) viewer.entities.remove(entity);
    rendered.clear();
  },
};
