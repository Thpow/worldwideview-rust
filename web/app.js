Cesium.Ion.defaultAccessToken = "";

const viewer = new Cesium.Viewer("cesiumContainer", {
  baseLayer: Cesium.ImageryLayer.fromProviderAsync(
    Cesium.TileMapServiceImageryProvider.fromUrl(
      "/vendor/cesium/Assets/Textures/NaturalEarthII",
    ),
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
viewer.camera.flyTo({
  destination: Cesium.Cartesian3.fromDegrees(-30, 25, 18_000_000),
  duration: 0,
});

const rendered = new Map();
const entityData = new Map();
const layerCounts = new Map();
const layerNames = new Map();
const entityCount = document.getElementById("entityCount");
const layerList = document.getElementById("layerList");
const connectionDot = document.getElementById("connectionDot");
const connectionText = document.getElementById("connectionText");

function layerColor(layerId) {
  if (layerId.includes("earthquake")) return Cesium.Color.ORANGE;
  if (layerId.includes("iss")) return Cesium.Color.CYAN;
  return Cesium.Color.WHITE;
}

function keyFor(entity) {
  return `${entity.layerId}/${entity.id}`;
}

function removeMissing(layerId, entities) {
  const present = new Set(entities.map((entity) => keyFor(entity)));
  for (const key of Array.from(rendered.keys())) {
    if (key.startsWith(`${layerId}/`) && !present.has(key)) {
      viewer.entities.remove(rendered.get(key));
      rendered.delete(key);
      entityData.delete(key);
    }
  }
}

function upsertEntity(entity) {
  const key = keyFor(entity);
  entityData.set(key, entity);
  const altitude = entity.position.altitude_meters ?? 0;
  const position = Cesium.Cartesian3.fromDegrees(
    entity.position.longitude,
    entity.position.latitude,
    Math.max(0, altitude),
  );
  const label = entity.label || entity.id;
  const magnitude = Number(entity.properties?.magnitude ?? entity.properties?.mag ?? 0);
  const pixelSize = entity.layerId.includes("earthquake") ? Math.min(18, 5 + magnitude * 1.7) : 10;
  const existing = rendered.get(key);
  if (existing) {
    existing.position = position;
    existing.label.text = label;
    return;
  }
  const cesiumEntity = viewer.entities.add({
    id: key,
    position,
    point: {
      pixelSize,
      color: layerColor(entity.layerId),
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
  });
  rendered.set(key, cesiumEntity);
}

function syncCounts() {
  layerCounts.clear();
  for (const entity of entityData.values()) {
    layerCounts.set(entity.layerId, (layerCounts.get(entity.layerId) || 0) + 1);
  }
  entityCount.textContent = String(entityData.size);
  renderLayers();
}

function renderEntities(entities) {
  const present = new Set(entities.map((entity) => keyFor(entity)));
  for (const key of Array.from(rendered.keys())) {
    if (!present.has(key)) {
      viewer.entities.remove(rendered.get(key));
      rendered.delete(key);
      entityData.delete(key);
    }
  }
  for (const entity of entities) upsertEntity(entity);
  syncCounts();
}

function renderLayers() {
  const ids = new Set([...layerNames.keys(), ...layerCounts.keys()]);
  layerList.innerHTML = "";
  for (const id of ids) {
    const node = document.createElement("section");
    node.className = "layer";
    const name = layerNames.get(id) || id;
    node.innerHTML = `<strong></strong><span></span>`;
    node.querySelector("strong").textContent = name;
    node.querySelector("span").textContent = `${layerCounts.get(id) || 0} entities`;
    layerList.appendChild(node);
  }
}

async function refresh() {
  const [entitiesResponse, layersResponse] = await Promise.all([
    fetch("/api/v1/entities/search"),
    fetch("/api/layers"),
  ]);
  const entities = await entitiesResponse.json();
  const layers = await layersResponse.json();
  for (const layer of layers) layerNames.set(layer.id, layer.name);
  renderEntities(entities);
}

function applyStreamEvent(event) {
  if (event.type === "ready") {
    renderEntities(event.entities || []);
    return;
  }
  if (event.type === "snapshot") {
    removeMissing(event.layer_id || event.layerId, event.entities || []);
    for (const entity of event.entities || []) upsertEntity(entity);
    syncCounts();
    return;
  }
  if (event.type === "upsert" && event.entity) {
    upsertEntity(event.entity);
    syncCounts();
  }
  if (event.type === "remove") {
    const key = `${event.layer_id || event.layerId}/${event.entity_id || event.entityId}`;
    if (rendered.has(key)) viewer.entities.remove(rendered.get(key));
    rendered.delete(key);
    entityData.delete(key);
    syncCounts();
  }
}

function connect() {
  const scheme = location.protocol === "https:" ? "wss" : "ws";
  const socket = new WebSocket(`${scheme}://${location.host}/api/stream`);
  socket.addEventListener("open", () => {
    connectionDot.className = "dot online";
    connectionText.textContent = "live";
  });
  socket.addEventListener("message", (message) => {
    try { applyStreamEvent(JSON.parse(message.data)); } catch (error) { console.warn(error); }
  });
  socket.addEventListener("close", () => {
    connectionDot.className = "dot offline";
    connectionText.textContent = "reconnecting";
    setTimeout(connect, 2500);
  });
}

document.getElementById("refreshButton").addEventListener("click", refresh);
refresh().catch(console.warn);
connect();
