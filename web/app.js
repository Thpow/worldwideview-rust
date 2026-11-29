import { icons as wwvLucideIcons, createElement as wwvCreateLucideElement } from "/vendor/lucide/lucide.bundle.mjs";

window.WwvFormatBridge = {
  timeString(ms) { return new Date(ms).toLocaleTimeString(); },
  dateTimeString(ms) { const date = new Date(ms); return `${date.toLocaleTimeString()} — ${date.toLocaleDateString()}`; },
};

window.WwvLucideBridge = {
  resolveIcon(icon, size = 18, color = "") {
    const node = wwvLucideIcons[icon] || wwvLucideIcons.Package;
    const element = wwvCreateLucideElement(node);
    element.setAttribute("width", String(size));
    element.setAttribute("height", String(size));
    if (color) element.setAttribute("color", color);
    element.setAttribute("aria-hidden", "true");
    return element.outerHTML;
  },
};

window.WwvHostStoreBridge = {
  store: null,
  scheduled: false,
  setStore(store) {
    this.store = store;
    this.syncNow();
  },
  sync() {
    if (!this.store || this.scheduled) return;
    this.scheduled = true;
    queueMicrotask(() => {
      this.scheduled = false;
      this.syncNow();
    });
  },
  syncNow() {
    if (!this.store || !window.WwvWasmBridge?.hostStateJson) return;
    const snapshot = window.WwvWasmBridge.hostStateJson();
    if (!snapshot || typeof snapshot !== "object") return;
    const dateOrNull = (value) => value === null || value === undefined ? null : new Date(value);
    if (snapshot.timeRange) {
      snapshot.timeRange = { start: dateOrNull(snapshot.timeRange.start), end: dateOrNull(snapshot.timeRange.end) };
    }
    snapshot.currentTime = dateOrNull(snapshot.currentTime);
    if (snapshot.entitiesByPlugin && typeof snapshot.entitiesByPlugin === "object") {
      for (const [pluginId, entities] of Object.entries(snapshot.entitiesByPlugin)) {
        snapshot.entitiesByPlugin[pluginId] = (Array.isArray(entities) ? entities : []).map((entity) => ({
          ...entity,
          timestamp: entity?.timestamp instanceof Date ? entity.timestamp : new Date(entity?.timestamp),
        }));
      }
    }
    if (snapshot.selectedEntity?.timestamp) snapshot.selectedEntity = { ...snapshot.selectedEntity, timestamp: new Date(snapshot.selectedEntity.timestamp) };
    if (snapshot.hoveredEntity?.timestamp) snapshot.hoveredEntity = { ...snapshot.hoveredEntity, timestamp: new Date(snapshot.hoveredEntity.timestamp) };
    this.store.setState(snapshot);
  },
};

window.WwvPluginCache = {
  memory: new Map(),
  db: null,
  opening: null,
  open() {
    if (this.db) return Promise.resolve(this.db);
    if (this.opening) return this.opening;
    this.opening = new Promise((resolve) => {
      const request = indexedDB.open("worldwideview-cache", 1);
      request.onupgradeneeded = () => {
        if (!request.result.objectStoreNames.contains("entities")) request.result.createObjectStore("entities");
      };
      request.onsuccess = () => { this.db = request.result; resolve(this.db); };
      request.onerror = () => resolve(null);
    });
    return this.opening;
  },
  set(pluginId, entities, ttlMs = 3600000) {
    const entry = { entities, timestamp: Date.now(), ttl: ttlMs };
    this.memory.set(pluginId, entry);
    this.open().then((db) => {
      if (!db) return;
      try { db.transaction("entities", "readwrite").objectStore("entities").put(entry, pluginId); } catch {}
    });
  },
  async get(pluginId) {
    const memory = this.memory.get(pluginId);
    if (memory && Date.now() - memory.timestamp <= memory.ttl) return memory.entities;
    if (memory) this.memory.delete(pluginId);
    const db = await this.open();
    if (!db) return null;
    return new Promise((resolve) => {
      try {
        const request = db.transaction("entities", "readonly").objectStore("entities").get(pluginId);
        request.onsuccess = () => {
          const entry = request.result;
          if (entry && Date.now() - entry.timestamp <= entry.ttl) { this.memory.set(pluginId, entry); resolve(entry.entities); } else { resolve(null); }
        };
        request.onerror = () => resolve(null);
      } catch { resolve(null); }
    });
  },
  invalidate(pluginId) {
    this.memory.delete(pluginId);
    this.open().then((db) => {
      if (!db) return;
      try { db.transaction("entities", "readwrite").objectStore("entities").delete(pluginId); } catch {}
    });
  },
  clear() {
    this.memory.clear();
    this.open().then((db) => {
      if (!db) return;
      try { db.transaction("entities", "readwrite").objectStore("entities").clear(); } catch {}
    });
  },
};

window.WwvPluginStreamClient = {
  engines: new Map(),
  normalizePluginId(id) { return String(id).replace(/_/g, "-"); },
  engine(pluginUrl) {
    const key = pluginUrl;
    if (!this.engines.has(key)) {
      this.engines.set(key, { ws: null, subscriptions: new Set(), reconnectAttempts: 0, reconnectTimer: null, cleanupTimer: null, stableTimer: null, frozen: false, awaitingWelcome: false, authTimeoutTimer: null });
    }
    return this.engines.get(key);
  },
  ticketAuthEnabledForPlugin(pluginId) {
    const configured = Array.isArray(window.WWV_TICKET_AUTH_PLUGINS) ? window.WWV_TICKET_AUTH_PLUGINS : [];
    return configured.includes(pluginId);
  },
  async fetchPluginTicket(pluginId) {
    const response = await fetch(`/api/auth/ticket?pluginId=${encodeURIComponent(pluginId)}`);
    if (!response.ok) throw new Error(`ticket fetch failed (${response.status})`);
    const data = await response.json();
    if (data.noCredential) return null;
    if (!data.token) throw new Error("ticket response missing token");
    return data.token;
  },
  connect(url) {
    const engine = this.engines.get(url);
    if (!engine || (engine.ws && engine.ws.readyState <= WebSocket.OPEN)) return;
    const ws = new WebSocket(url);
    engine.ws = ws;
    ws.onopen = () => {
      clearTimeout(engine.stableTimer);
      engine.stableTimer = setTimeout(() => { engine.reconnectAttempts = 0; }, 5000);
      const ticketPlugin = [...engine.subscriptions].find((id) => this.ticketAuthEnabledForPlugin(id));
      if (!ticketPlugin) {
        for (const pluginId of engine.subscriptions) this.send(engine, { action: "subscribe", pluginId });
        return;
      }
      engine.awaitingWelcome = true;
      this.fetchPluginTicket(ticketPlugin).then((ticket) => {
        if (!ticket) {
          engine.awaitingWelcome = false;
          for (const pluginId of engine.subscriptions) this.send(engine, { action: "subscribe", pluginId });
          return;
        }
        this.send(engine, { type: "auth", v: 1, token: ticket });
        clearTimeout(engine.authTimeoutTimer);
        engine.authTimeoutTimer = setTimeout(() => {
          if (engine.awaitingWelcome) engine.ws?.close();
        }, 3000);
      }).catch((error) => {
        console.error("plugin ticket fetch failed", error);
        engine.ws?.close();
      });
    };
    ws.onmessage = (event) => {
      try { this.handleFrame(JSON.parse(event.data)); } catch (error) { console.error("plugin stream frame failed", error); }
    };
    ws.onclose = () => {
      if (engine.ws === ws) engine.ws = null;
      engine.awaitingWelcome = false;
      clearTimeout(engine.authTimeoutTimer);
      engine.authTimeoutTimer = null;
      clearTimeout(engine.stableTimer);
      engine.stableTimer = null;
      if (!engine.subscriptions.size || engine.frozen) return;
      if (engine.ws && engine.ws.readyState <= WebSocket.OPEN) return;
      const delay = Math.min(5000 * Math.pow(2, engine.reconnectAttempts++), 60000) + Math.random() * 4000;
      clearTimeout(engine.reconnectTimer);
      engine.reconnectTimer = setTimeout(() => this.connect(url), delay);
    };
    ws.onerror = () => {};
  },
  send(engine, message) {
    if (engine.ws?.readyState === WebSocket.OPEN) engine.ws.send(JSON.stringify(message));
  },
  subscribe(pluginId, url) {
    if (!url) return;
    const engine = this.engine(url);
    clearTimeout(engine.cleanupTimer);
    engine.cleanupTimer = null;
    engine.subscriptions.add(pluginId);
    this.connect(url);
    if (!engine.awaitingWelcome) this.send(engine, { action: "subscribe", pluginId });
  },
  unsubscribe(pluginId, url) {
    const engine = this.engines.get(url);
    if (!engine) return;
    engine.subscriptions.delete(pluginId);
    this.send(engine, { action: "unsubscribe", pluginId });
    if (!engine.subscriptions.size && !engine.cleanupTimer) {
      engine.cleanupTimer = setTimeout(() => {
        clearTimeout(engine.reconnectTimer);
        clearTimeout(engine.stableTimer);
        clearTimeout(engine.authTimeoutTimer);
        engine.authTimeoutTimer = null;
        engine.ws?.close();
        this.engines.delete(url);
      }, 30000);
    }
  },
  handleFrame(frame) {
    if (frame.type === "welcome") {
      for (const engine of this.engines.values()) {
        if (!engine.awaitingWelcome) continue;
        engine.awaitingWelcome = false;
        clearTimeout(engine.authTimeoutTimer);
        engine.authTimeoutTimer = null;
        for (const pluginId of engine.subscriptions) this.send(engine, { action: "subscribe", pluginId });
      }
      return;
    }
    if (!frame.pluginId) return;
    const pluginId = this.normalizePluginId(frame.pluginId);
    if (frame.type === "status") {
      if (frame.health) window.WwvWasmBridge?.updateSeederHealth?.(pluginId, frame.health);
      return;
    }
    if (frame.type !== "data" || frame.payload === undefined) return;
    const managed = window.WwvPluginRuntime?.plugins?.get(pluginId);
    const plugin = managed?.instance || managed;
    if (!Array.isArray(frame.payload) && typeof frame.payload?.fetchedAt === "string") {
      window.WwvWasmBridge?.setLayerFetchedAt?.(pluginId, frame.payload.fetchedAt);
    }
    let entities = frame.payload;
    const existing = (window.WwvWasmBridge?.layerEntitiesJson?.(pluginId) || []).map((entity) => ({
      ...entity,
      timestamp: entity?.timestamp instanceof Date ? entity.timestamp : new Date(entity?.timestamp),
    }));
    if (plugin && typeof plugin.mapWebsocketPayload === "function") {
      entities = plugin.mapWebsocketPayload(frame.payload, existing);
    } else if (!Array.isArray(frame.payload) && Array.isArray(frame.payload?.items)) {
      entities = frame.payload.items;
    } else if (!Array.isArray(frame.payload)) {
      console.warn(`stream payload for ${pluginId} requires mapWebsocketPayload`);
      return;
    }
    entities = window.WwvPluginRuntime._normalizeEntities(entities);
    window.WwvWasmBridge?.pluginDataUpdate?.(pluginId, entities);
  },
};

window.addEventListener("pagehide", (event) => {
  if (!event.persisted) return;
  for (const engine of window.WwvPluginStreamClient.engines.values()) {
    engine.frozen = true;
    clearTimeout(engine.reconnectTimer);
    engine.reconnectTimer = null;
    clearTimeout(engine.stableTimer);
    engine.stableTimer = null;
    clearTimeout(engine.authTimeoutTimer);
    engine.authTimeoutTimer = null;
    engine.awaitingWelcome = false;
    if (engine.ws && engine.ws.readyState <= WebSocket.OPEN) engine.ws.close();
  }
});
function restorePluginStreams() {
  for (const [url, engine] of window.WwvPluginStreamClient.engines.entries()) {
    engine.frozen = false;
    if (!engine.subscriptions.size) continue;
    engine.reconnectAttempts = 0;
    clearTimeout(engine.reconnectTimer);
    engine.reconnectTimer = null;
    window.WwvPluginStreamClient.connect(url);
  }
}
window.addEventListener("pageshow", (event) => {
  if (event.persisted) restorePluginStreams();
});
document.addEventListener("visibilitychange", () => {
  if (document.visibilityState === "visible") restorePluginStreams();
});

window.wwvDebugConnections = () => {
  const rows = [];
  for (const [url, engine] of window.WwvPluginStreamClient.engines.entries()) {
    rows.push({
      "Engine URL": url,
      Status: engine.ws ? ["CONNECTING", "OPEN", "CLOSING", "CLOSED"][engine.ws.readyState] || "UNKNOWN" : "DISCONNECTED",
      "Plugins Subscribed": [...engine.subscriptions].join(", ") || "(None)",
    });
  }
  console.groupCollapsed("[WSClient] Active Engine Connections Matrix");
  console.table(rows);
  console.groupEnd();
};



window.WwvPannableViews = {
  states: new WeakMap(),
  state(el) {
    if (!this.states.has(el)) this.states.set(el, { zoom: 1, panX: 0, panY: 0, pointers: new Map(), panning: false, startX: 0, startY: 0, panStartX: 0, panStartY: 0, pinchDistance: null, pinchZoom: 1 });
    return this.states.get(el);
  },
  clampPan(x, y, zoom) {
    if (zoom <= 1) return { x: 0, y: 0 };
    const limit = ((zoom - 1) / zoom) * 50;
    return { x: Math.max(-limit, Math.min(limit, x)), y: Math.max(-limit, Math.min(limit, y)) };
  },
  apply(el) {
    const state = this.state(el);
    const content = el.querySelector(".pannable-view__content");
    const zoomBadge = el.querySelector(".pannable-view__zoom");
    const reset = el.querySelector(".pannable-view__reset");
    if (content) content.style.transform = `scale(${state.zoom}) translate(${state.panX}%, ${state.panY}%)`;
    if (zoomBadge) { zoomBadge.textContent = `${state.zoom.toFixed(1)}×`; zoomBadge.classList.toggle("hidden", state.zoom <= 1.01); }
    if (reset) reset.classList.toggle("hidden", state.zoom <= 1.01);
    el.classList.toggle("pannable-view--panning", state.panning);
    el.style.cursor = state.zoom > 1.01 ? (state.panning ? "grabbing" : "grab") : "default";
  },
  distance(pointers) {
    const points = Array.from(pointers.values());
    if (points.length < 2) return 0;
    return Math.hypot(points[0].x - points[1].x, points[0].y - points[1].y);
  },
  center(pointers) {
    const points = Array.from(pointers.values());
    return { x: points.reduce((sum, p) => sum + p.x, 0) / points.length, y: points.reduce((sum, p) => sum + p.y, 0) / points.length };
  },
};
document.addEventListener("wheel", (event) => {
  const el = event.target.closest?.("[data-pannable]");
  if (!el) return;
  event.stopPropagation();
  const state = window.WwvPannableViews.state(el);
  const delta = event.deltaY > 0 ? -0.15 : 0.15;
  state.zoom = Math.max(1, Math.min(8, state.zoom + delta * state.zoom));
  if (state.zoom <= 1) { state.panX = 0; state.panY = 0; }
  else Object.assign(state, (({x,y})=>({panX:x,panY:y}))(window.WwvPannableViews.clampPan(state.panX, state.panY, state.zoom)));
  window.WwvPannableViews.apply(el);
}, { passive: true, capture: true });
document.addEventListener("pointerdown", (event) => {
  const el = event.target.closest?.("[data-pannable]");
  if (!el || event.target.closest?.(".pannable-view__reset")) return;
  event.preventDefault();
  event.target.setPointerCapture?.(event.pointerId);
  const state = window.WwvPannableViews.state(el);
  state.pointers.set(event.pointerId, { x: event.clientX, y: event.clientY });
  if (state.pointers.size === 1 && state.zoom > 1) {
    state.panning = true; state.startX = event.clientX; state.startY = event.clientY; state.panStartX = state.panX; state.panStartY = state.panY;
  } else if (state.pointers.size === 2) {
    state.panning = false; state.pinchDistance = window.WwvPannableViews.distance(state.pointers); state.pinchZoom = state.zoom;
    const center = window.WwvPannableViews.center(state.pointers); state.startX = center.x; state.startY = center.y; state.panStartX = state.panX; state.panStartY = state.panY;
  }
  window.WwvPannableViews.apply(el);
});
document.addEventListener("pointermove", (event) => {
  const el = event.target.closest?.("[data-pannable]");
  if (!el) return;
  const state = window.WwvPannableViews.state(el);
  if (!state.pointers.has(event.pointerId)) return;
  state.pointers.set(event.pointerId, { x: event.clientX, y: event.clientY });
  const rect = el.getBoundingClientRect();
  if (state.pointers.size === 1 && state.panning) {
    const dx = (((event.clientX - state.startX) / rect.width) * 100) / state.zoom;
    const dy = (((event.clientY - state.startY) / rect.height) * 100) / state.zoom;
    const pan = window.WwvPannableViews.clampPan(state.panStartX + dx, state.panStartY + dy, state.zoom);
    state.panX = pan.x; state.panY = pan.y;
  } else if (state.pointers.size === 2 && state.pinchDistance) {
    const scale = window.WwvPannableViews.distance(state.pointers) / state.pinchDistance;
    state.zoom = Math.max(1, Math.min(8, state.pinchZoom * scale));
    const center = window.WwvPannableViews.center(state.pointers);
    const dx = (((center.x - state.startX) / rect.width) * 100) / state.zoom;
    const dy = (((center.y - state.startY) / rect.height) * 100) / state.zoom;
    const pan = window.WwvPannableViews.clampPan(state.panStartX + dx, state.panStartY + dy, state.zoom);
    state.panX = state.zoom <= 1 ? 0 : pan.x; state.panY = state.zoom <= 1 ? 0 : pan.y;
  }
  window.WwvPannableViews.apply(el);
});
for (const type of ["pointerup", "pointercancel"]) document.addEventListener(type, (event) => {
  const el = event.target.closest?.("[data-pannable]");
  if (!el) return;
  const state = window.WwvPannableViews.state(el);
  state.pointers.delete(event.pointerId);
  if (state.pointers.size < 2) state.pinchDistance = null;
  if (state.pointers.size === 1) {
    const remaining = Array.from(state.pointers.values())[0];
    state.startX = remaining.x; state.startY = remaining.y; state.panStartX = state.panX; state.panStartY = state.panY; state.panning = state.zoom > 1;
  }
  if (!state.pointers.size) state.panning = false;
  window.WwvPannableViews.apply(el);
});
document.addEventListener("click", (event) => {
  const reset = event.target.closest?.(".pannable-view__reset");
  if (!reset) return;
  const el = reset.closest("[data-pannable]");
  const state = window.WwvPannableViews.state(el);
  state.zoom = 1; state.panX = 0; state.panY = 0; state.panning = false;
  window.WwvPannableViews.apply(el);
});

window.WwvHlsPlayer = {
  instances: new Map(),
  hydrate(root = document) {
    for (const video of root.querySelectorAll("video[data-hls-src]")) this.attach(video);
  },
  attach(video) {
    if (!video || this.instances.has(video)) return;
    const src = video.dataset.hlsSrc;
    if (!src) return;
    const state = { hls: null, cleanup: null };
    if (video.canPlayType("application/vnd.apple.mpegurl")) {
      video.src = src;
      state.cleanup = () => video.removeAttribute("src");
    } else if (window.Hls?.isSupported?.()) {
      const hls = new window.Hls({ enableWorker: true, lowLatencyMode: true });
      state.hls = hls;
      hls.loadSource(src);
      hls.attachMedia(video);
      hls.on(window.Hls.Events.MANIFEST_PARSED, () => {
        video.play().catch(() => {});
      });
      hls.on(window.Hls.Events.ERROR, (_event, data) => {
        if (data?.fatal) {
          console.warn(`[hls] fatal playback error: ${data.details || "unknown"}`);
          this.detach(video);
        }
      });
    } else {
      console.warn("[hls] playback is not supported in this browser");
    }
    this.instances.set(video, state);
  },
  detach(video) {
    const state = this.instances.get(video);
    if (!state) return;
    try { state.hls?.destroy(); } catch {}
    try { state.cleanup?.(); } catch {}
    this.instances.delete(video);
  },
  sweep() {
    const active = new Set(document.querySelectorAll("video[data-hls-src]"));
    for (const video of active) this.attach(video);
    for (const video of Array.from(this.instances.keys())) {
      if (!active.has(video) || !video.isConnected) this.detach(video);
    }
  },
};
new MutationObserver(() => window.WwvHlsPlayer.sweep()).observe(document.documentElement, { childList: true, subtree: true });

window.WwvPluginRuntime = {
  plugins: new Map(),


  _hostGlobalsPromise: null,

  async _injectHostGlobals() {
    if (globalThis.__WWV_HOST__) return;
    if (!this._hostGlobalsPromise) {
      this._hostGlobalsPromise = Promise.all([
        import("./vendor/react/react.bundle.mjs"),
        import("./vendor/react/react-dom.bundle.mjs"),
        import("./vendor/react/react-dom-client.bundle.mjs"),
        import("./vendor/react/zustand.bundle.mjs"),
        import("./vendor/resium/resium.bundle.mjs"),
      ]).then(([ReactModule, ReactDomModule, client, zustand, Resium]) => {
        const React = ReactModule.default || ReactModule;
        const ReactDOM = Object.assign({}, ReactDomModule, ReactDomModule.default || {}, {
          createRoot: client.createRoot,
          hydrateRoot: client.hydrateRoot,
        });
        const jsx = (type, props, key) => {
          const config = { ...(props || {}) };
          if (key !== undefined) config.key = key;
          return React.createElement(type, config);
        };
        const jsxRuntime = { jsx, jsxs: jsx, Fragment: React.Fragment };
        const escapeHtml = (value) => String(value).replace(/[&<>"']/g, (char) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[char]));
        const renderStaticMarkup = (node) => {
          if (node === null || node === undefined || typeof node === "boolean") return "";
          if (typeof node === "string" || typeof node === "number") return escapeHtml(node);
          if (Array.isArray(node)) return node.map(renderStaticMarkup).join("");
          if (typeof node !== "object") return "";
          const type = node.type;
          const props = node.props || {};
          if (type === React.Fragment) return renderStaticMarkup(props.children);
          if (typeof type === "function") return renderStaticMarkup(type(props));
          if (type && typeof type === "object" && typeof type.render === "function") {
            return renderStaticMarkup(type.render(props, null));
          }
          if (typeof type !== "string") return "";
          const attrs = [];
          for (const [rawName, value] of Object.entries(props)) {
            if (rawName === "children" || rawName === "dangerouslySetInnerHTML" || value === false || value === null || value === undefined) continue;
            const name = rawName === "className" ? "class" : rawName === "htmlFor" ? "for" : rawName;
            if (value === true) attrs.push(` ${name}`);
            else attrs.push(` ${name}="${escapeHtml(value)}"`);
          }
          const inner = props.dangerouslySetInnerHTML?.__html ?? renderStaticMarkup(props.children);
          return `<${type}${attrs.join("")}>${inner}</${type}>`;
        };
        const createSvgIconUrl = (Icon, opts = {}) => {
          const {
            background = true,
            backgroundColor = "rgba(15, 23, 42, 0.85)",
            size = 32,
            ...iconProps
          } = opts;
          const innerSvg = renderStaticMarkup(React.createElement(Icon, { size, ...iconProps }));
          if (!background) return `data:image/svg+xml;charset=utf-8,${encodeURIComponent(innerSvg)}`;
          const padding = 6;
          const totalSize = size + padding * 2;
          const center = totalSize / 2;
          const radius = totalSize / 2 - 1;
          const wrappedSvg = `<svg xmlns="http://www.w3.org/2000/svg" width="${totalSize}" height="${totalSize}" viewBox="0 0 ${totalSize} ${totalSize}"><circle cx="${center}" cy="${center}" r="${radius}" fill="${backgroundColor}" /><g transform="translate(${padding}, ${padding})">${innerSvg}</g></svg>`;
          return `data:image/svg+xml;charset=utf-8,${encodeURIComponent(wrappedSvg)}`;
        };
        const pluginRuntime = this;
        const pluginManager = {
          cacheMaxAgeMs: 3600000,
          _entities(pluginId) {
            const entities = window.WwvWasmBridge?.layerEntitiesJson?.(pluginId);
            return (Array.isArray(entities) ? entities : []).map((entity) => ({
              ...entity,
              timestamp: entity?.timestamp instanceof Date ? entity.timestamp : new Date(entity?.timestamp),
            }));
          },
          _managed(pluginId) {
            const managed = pluginRuntime.plugins.get(pluginId);
            if (!managed) return undefined;
            return {
              plugin: managed.instance,
              enabled: Boolean(window.WwvWasmBridge?.layerEnabled?.(pluginId)),
              entities: this._entities(pluginId),
              context: managed.context,
            };
          },
          async registerPlugin(plugin) {
            if (!plugin?.id) throw new Error("Plugin does not expose a valid id");
            if (pluginRuntime.plugins.has(plugin.id)) {
              console.warn(`[PluginManager] Plugin "${plugin.id}" already registered`);
              return;
            }
            const context = pluginRuntime._context(plugin, null);
            await plugin.initialize(context);
            pluginRuntime.plugins.set(plugin.id, { instance: plugin, manifest: null, context });
          },
          async enablePlugin(pluginId) {
            window.WwvWasmBridge?.agentAction?.({ action: "layer_toggle", pluginId, enabled: true });
          },
          disablePlugin(pluginId) {
            window.WwvWasmBridge?.agentAction?.({ action: "layer_toggle", pluginId, enabled: false });
          },
          unregisterPlugin(pluginId) {
            const managed = pluginRuntime.plugins.get(pluginId);
            this.disablePlugin(pluginId);
            if (managed?.instance && typeof managed.instance.destroy === "function") {
              try { managed.instance.destroy(); } catch {}
            }
            pluginRuntime.plugins.delete(pluginId);
            window.WwvPluginCache?.invalidate?.(pluginId);
          },
          togglePlugin(pluginId) {
            window.WwvWasmBridge?.agentAction?.({ action: "layer_toggle", pluginId, enabled: !window.WwvWasmBridge?.layerEnabled?.(pluginId) });
          },
          async fetchForPlugin(pluginId, timeRange) {
            const managed = pluginRuntime.plugins.get(pluginId);
            if (!managed || !window.WwvWasmBridge?.layerEnabled?.(pluginId) || typeof managed.instance.fetch !== "function") return;
            managed.context.timeRange = pluginRuntime._timeRange(timeRange);
            const entities = pluginRuntime._normalizeEntities(await managed.instance.fetch(managed.context.timeRange));
            window.WwvWasmBridge?.pluginDataUpdate?.(pluginId, entities);
          },
          getPlugin(pluginId) {
            return this._managed(pluginId);
          },
          getAllPlugins() {
            return [...pluginRuntime.plugins.keys()].map((pluginId) => this._managed(pluginId)).filter(Boolean);
          },
          getEnabledPlugins() {
            return this.getAllPlugins().filter((managed) => managed.enabled);
          },
          getEntities(pluginId) {
            return this._entities(pluginId);
          },
          getAllEntities() {
            return this.getEnabledPlugins().flatMap((managed) => managed.entities);
          },
          async updateTimeRange(timeRange) {
            await Promise.allSettled(this.getEnabledPlugins().map((managed) => this.fetchForPlugin(managed.plugin.id, timeRange)));
          },
          setCacheMaxAge(age) {
            this.cacheMaxAgeMs = Number(age) || this.cacheMaxAgeMs;
          },
          async loadFromManifest(manifest) {
            await pluginRuntime.loadPlugin(manifest);
          },
          getManifest(pluginId) {
            return pluginRuntime.plugins.get(pluginId)?.manifest;
          },
          destroy() {
            for (const [pluginId, managed] of pluginRuntime.plugins.entries()) {
              try { managed.instance?.destroy?.(); } catch {}
              pluginRuntime.plugins.delete(pluginId);
            }
          },
        };
        const cleanStreamUrl = (url) => String(url || "").replace(/^(video|image|url):/, "").trim();
        const isHlsUrl = (url) => { const lower = cleanStreamUrl(url).toLowerCase(); return lower.endsWith(".m3u8") || lower.includes(".m3u8?"); };
        const isKnownVideoPlatform = (url) => {
          const cleaned = cleanStreamUrl(url);
          try {
            const parsed = new URL(cleaned);
            const host = parsed.hostname.toLowerCase();
            const pathAndQuery = `${parsed.pathname}${parsed.search}`.toLowerCase();
            return ["youtube.com", "youtu.be", "youtube-nocookie.com", "twitch.tv", "vimeo.com", "webcamera.pl", "ivideon.com", "rtsp.me", "bnu.tv"].some((domain) => host === domain || host.endsWith(`.${domain}`)) || host.includes("player.") || pathAndQuery.includes("/player/") || pathAndQuery.includes(".html");
          } catch { const lower = cleaned.toLowerCase(); return lower.includes("/player/") || lower.includes(".html"); }
        };
        const youtubeEmbedUrl = (url) => {
          const cleaned = cleanStreamUrl(url);
          try {
            const parsed = new URL(cleaned);
            const host = parsed.hostname.toLowerCase();
            if (!["youtube.com", "www.youtube.com", "m.youtube.com", "youtube-nocookie.com", "www.youtube-nocookie.com", "youtu.be"].includes(host)) return cleaned;
            const u = new URL(host === "youtu.be" ? cleaned.replace("youtu.be/", "youtube.com/embed/") : cleaned);
            if (u.pathname.startsWith("/watch")) { u.pathname = `/embed/${u.searchParams.get("v")}`; u.search = ""; }
            if (!u.searchParams.has("autoplay")) u.searchParams.set("autoplay", "1");
            u.searchParams.set("enablejsapi", "1");
            return u.toString();
          } catch { return cleaned; }
        };
        const proxiedStreamUrl = (url) => `/api/camera/proxy/stream?url=${encodeURIComponent(cleanStreamUrl(url))}`;
        const proxiedIframeUrl = (url) => `/api/camera/proxy/iframe?url=${encodeURIComponent(cleanStreamUrl(url))}`;
        const majorVideoPlatform = (url) => {
          try { const host = new URL(url).hostname.toLowerCase(); return ["youtube.com", "youtu.be", "youtube-nocookie.com", "twitch.tv", "vimeo.com"].some((domain) => host === domain || host.endsWith(`.${domain}`)); } catch { return false; }
        };
        const streamErrorMessage = (url) => cleanStreamUrl(url).startsWith("http://") && window.location.protocol === "https:" ? "Mixed Content Error: Connection blocked because the stream uses insecure HTTP on a secure HTTPS site." : isHlsUrl(url) ? "Unsupported Format: HLS streams (.m3u8) require a dedicated player and cannot be displayed directly as an image." : "Stream Failed: The stream might be offline, unreachable due to CORS restrictions, or restricted by the provider.";
        const icon = (name, size = 14, style) => React.createElement("span", { style: { display: "inline-flex", ...style }, dangerouslySetInnerHTML: { __html: window.WwvLucideBridge.resolveIcon(name, size) } });
        const CameraStream = ({ streamUrl = "", previewUrl, isIframe = false, label, className = "", id }) => {
          const addFloatingStream = useStore((state) => state.addFloatingStream);
          const [isPlaying, setIsPlaying] = React.useState(false);
          const [isLoading, setIsLoading] = React.useState(false);
          const [error, setError] = React.useState(null);
          const [hlsFailed, setHlsFailed] = React.useState(false);
          const [activeStreamUrl, setActiveStreamUrl] = React.useState(cleanStreamUrl(streamUrl));
          const [refreshTick, setRefreshTick] = React.useState(0);
          React.useEffect(() => {
            const cleaned = cleanStreamUrl(streamUrl);
            setIsPlaying(false); setError(null); setIsLoading(false); setHlsFailed(false); setActiveStreamUrl(cleaned);
          }, [streamUrl]);
          const isImageSource = !isHlsUrl(activeStreamUrl) && !isIframe && !isKnownVideoPlatform(activeStreamUrl);
          React.useEffect(() => {
            if (!isPlaying || !isImageSource) return undefined;
            const timer = setInterval(() => setRefreshTick((value) => value + 1), 10000);
            return () => clearInterval(timer);
          }, [isPlaying, isImageSource]);
          const stop = (event) => { event?.stopPropagation?.(); setIsPlaying(false); setIsLoading(false); setError(null); setHlsFailed(false); };
          const play = (event) => { event?.stopPropagation?.(); setError(null); setIsLoading(true); setIsPlaying(true); };
          const popOut = (event) => {
            event?.stopPropagation?.();
            addFloatingStream?.({ id: id || `stream-${Math.random().toString(36).slice(2, 11)}`, streamUrl: activeStreamUrl, isIframe, label: label || "Camera Stream" });
            stop();
          };
          const mediaStyle = { position: "absolute", inset: 0, width: "100%", height: "100%", border: 0, objectFit: "contain" };
          let media;
          if (isHlsUrl(activeStreamUrl) && !hlsFailed) {
            const src = proxiedStreamUrl(activeStreamUrl);
            media = React.createElement("video", { src, "data-hls-src": src, style: mediaStyle, controls: true, autoPlay: true, muted: true, playsInline: true, onCanPlay: () => setIsLoading(false), onError: () => { if (previewUrl) setHlsFailed(true); else setError(streamErrorMessage(activeStreamUrl)); setIsLoading(false); } });
          } else if (isIframe || isKnownVideoPlatform(activeStreamUrl)) {
            let embed = youtubeEmbedUrl(activeStreamUrl);
            const major = majorVideoPlatform(embed);
            if (!major) embed = proxiedIframeUrl(embed);
            media = React.createElement("iframe", { src: embed, sandbox: major ? undefined : "allow-scripts allow-presentation", style: mediaStyle, onLoad: () => setIsLoading(false), onError: () => { setError("Stream integration failed: The provider may have blocked embedding this video or the source is unavailable."); setIsLoading(false); }, allow: "autoplay; encrypted-media; picture-in-picture; web-share", referrerPolicy: "strict-origin-when-cross-origin", allowFullScreen: true });
          } else {
            const fallback = hlsFailed && previewUrl ? previewUrl : activeStreamUrl;
            const resolved = proxiedStreamUrl(fallback);
            const src = refreshTick ? `${resolved}${resolved.includes("?") ? "&" : "?"}_t=${refreshTick}` : resolved;
            media = React.createElement("img", { src, alt: label || "Live camera stream", style: { maxWidth: "100%", maxHeight: "100%", objectFit: "contain" }, onLoad: () => setIsLoading(false), onError: () => { setError(streamErrorMessage(fallback)); setIsLoading(false); } });
          }
          const buttonStyle = { display: "flex", alignItems: "center", justifyContent: "center", width: 28, height: 28, borderRadius: "50%", background: "rgba(0,0,0,.6)", color: "rgba(255,255,255,.72)", border: "none", cursor: "pointer" };
          const overlayButton = (onClick, title, child) => React.createElement("button", { type: "button", onClick, style: buttonStyle, title }, child);
          const controls = React.createElement("div", { style: { position: "absolute", top: 8, right: 8, display: "flex", gap: 6, zIndex: 40 } },
            overlayButton(popOut, "Pop out video", icon("Maximize2", 12)),
            React.createElement("a", { href: activeStreamUrl, target: "_blank", rel: "noopener noreferrer", style: { ...buttonStyle, textDecoration: "none" }, title: "Open in new tab" }, icon("ExternalLink", 12)),
            overlayButton(stop, "Stop Stream", icon("Square", 10)));
          if (!isPlaying) {
            return React.createElement("div", { className, style: { position: "relative", width: "100%", aspectRatio: "16/9", background: "#050505", borderRadius: 8, border: "1px solid rgba(255,255,255,.1)", overflow: "hidden" } },
              React.createElement("div", { style: { position: "absolute", inset: 0, cursor: "pointer", zIndex: 10, display: "flex", alignItems: "center", justifyContent: "center" }, onClick: play },
                previewUrl ? React.createElement("img", { src: proxiedStreamUrl(previewUrl), alt: label || "Camera preview", style: { position: "absolute", inset: 0, width: "100%", height: "100%", objectFit: "cover", opacity: .6 } }) : null,
                React.createElement("div", { style: { position: "relative", zIndex: 11, display: "flex", width: 48, height: 48, alignItems: "center", justifyContent: "center", borderRadius: "50%", background: "rgba(37,99,235,.9)", color: "white" } }, icon("Play", 20, { marginLeft: 2 })),
                React.createElement("div", { style: { position: "absolute", top: 8, right: 8, zIndex: 12 } }, overlayButton(popOut, "Pop out video", icon("Maximize2", 12)))));
          }
          return React.createElement("div", { className, style: { position: "relative", width: "100%", aspectRatio: "16/9", background: "#050505", borderRadius: 8, border: "1px solid rgba(255,255,255,.1)", overflow: "hidden", display: "flex", alignItems: "center", justifyContent: "center" } },
            media,
            isLoading ? React.createElement("div", { style: { position: "absolute", inset: 0, display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "center", background: "rgba(0,0,0,.6)", zIndex: 20 } }, icon("Loader2", 24), React.createElement("span", { style: { marginTop: 8, fontSize: 10, color: "rgba(255,255,255,.6)", textTransform: "uppercase", letterSpacing: 2 } }, "Connecting")) : null,
            error ? React.createElement("div", { style: { position: "absolute", inset: 0, display: "flex", flexDirection: "column", alignItems: "center", justifyContent: "center", background: "rgba(0,0,0,.9)", padding: 16, textAlign: "center", zIndex: 30 } }, icon("AlertCircle", 24), React.createElement("p", { style: { fontSize: 10, color: "rgba(255,255,255,.7)", maxWidth: 200 } }, error), React.createElement("button", { type: "button", onClick: stop, style: { marginTop: 12, fontSize: 10, color: "#60a5fa", background: "none", border: "none", cursor: "pointer" } }, "Reset Stream")) : null,
            controls);
        };
        const WWVPluginSDK = {
          createSvgIconUrl,
          DEFAULT_ICON_SIZE: 32,
          dtProp: (iso) => iso ? `datetime:${iso}` : null,
          urlProp: (href) => href ? `url:${href}` : null,
          imageProp: (src) => src ? `image:${src}` : null,
          videoProp: (href) => href ? `video:${href}` : null,
        };
        const hostStore = zustand.create((set, get) => ({
          entitiesByPlugin: {},
          layers: {},
          currentTime: new Date(),
          timeWindow: "24h",
          timeRange: pluginRuntime._timeRange(),
          isPlaying: false,
          playbackSpeed: 1,
          isPlaybackMode: false,
          playbackTime: Date.now(),
          timelineAvailability: {},
          theme: "black",
          leftSidebarOpen: true,
          rightSidebarOpen: false,
          configPanelOpen: true,
          filterPanelOpen: false,
          selectedEntity: null,
          hoveredEntity: null,
          hoveredScreenPosition: null,
          lockedEntityId: null,
          floatingStreams: [],
          activeConfigTab: "filters",
          highlightLayerId: null,
          openMobilePanel: null,
          feedbackDialogOpen: false,
          activeBottomPanel: null,
          bottomPanelHeight: 220,
          errorToastMessage: null,
          filters: {},
          dataConfig: { pollingIntervals: {}, pluginSettings: {}, cacheEnabled: true, cacheMaxAge: 3600000 },
          mapConfig: {},
          favorites: [],
          alertUnreadCount: 0,
          seederHealth: {},
          setEntities: (pluginId, entities) => set((state) => ({ entitiesByPlugin: { ...state.entitiesByPlugin, [pluginId]: entities } })),
          clearEntities: (pluginId) => set((state) => {
            const entitiesByPlugin = { ...state.entitiesByPlugin };
            delete entitiesByPlugin[pluginId];
            return { entitiesByPlugin };
          }),
          getAllEntities: () => Object.values(get().entitiesByPlugin).flat(),
          toggleLayer: (pluginId) => pluginManager.togglePlugin(pluginId),
          setLayerEnabled: (pluginId, enabled) => window.WwvWasmBridge?.agentAction?.({ action: "layer_toggle", pluginId, enabled }),
          setEntityCount: (pluginId, count) => set((state) => ({ layers: { ...state.layers, [pluginId]: { ...(state.layers[pluginId] || {}), entityCount: count } } })),
          setLayerLoading: (pluginId, loading) => set((state) => ({ layers: { ...state.layers, [pluginId]: { ...(state.layers[pluginId] || {}), loading } } })),
          setLayerFetchedAt: (pluginId, fetchedAt) => set((state) => ({ layers: { ...state.layers, [pluginId]: { ...(state.layers[pluginId] || {}), fetchedAt } } })),
          setLayerBudget: (pluginId, budget) => set((state) => ({ layers: { ...state.layers, [pluginId]: { ...(state.layers[pluginId] || {}), ...budget } } })),
          initLayer: (pluginId, defaultEnabled = false) => set((state) => state.layers[pluginId] ? {} : { layers: { ...state.layers, [pluginId]: { enabled: defaultEnabled, entityCount: 0, loading: false } } }),
          removeLayer: (pluginId) => set((state) => {
            const layers = { ...state.layers };
            delete layers[pluginId];
            return { layers };
          }),
          setCurrentTime: (currentTime) => set({ currentTime }),
          setTimeWindow: (timeWindow) => {
            const hours = { "1h": 1, "6h": 6, "24h": 24, "48h": 48, "7d": 168 }[timeWindow] || 24;
            const end = new Date();
            const start = new Date(end.getTime() - hours * 3600000);
            set({ timeWindow, timeRange: { start, end } });
          },
          setTimeRange: (timeRange) => set({ timeRange }),
          setPlaying: (isPlaying) => set({ isPlaying }),
          setPlaybackSpeed: (playbackSpeed) => set({ playbackSpeed }),
          setPlaybackMode: (isPlaybackMode) => set({ isPlaybackMode }),
          setPlaybackTime: (playbackTime) => set({ playbackTime }),
          setTimelineAvailability: (pluginId, availability) => set((state) => ({ timelineAvailability: { ...state.timelineAvailability, [pluginId]: availability } })),
          setTheme: (theme) => set({ theme }),
          setSelectedEntity: (selectedEntity) => set({ selectedEntity }),
          setHoveredEntity: (hoveredEntity, hoveredScreenPosition = null) => set({ hoveredEntity, hoveredScreenPosition }),
          setLockedEntityId: (lockedEntityId) => set({ lockedEntityId }),
          setActiveConfigTab: (activeConfigTab) => set({ activeConfigTab }),
          setHighlightLayerId: (highlightLayerId) => set({ highlightLayerId }),
          setActiveBottomPanel: (activeBottomPanel) => set({ activeBottomPanel }),
          addFloatingStream: (stream) => window.WwvWasmBridge?.addFloatingStream?.(
            stream.id || `stream-${Math.random().toString(36).slice(2, 11)}`,
            stream.streamUrl || "",
            Boolean(stream.isIframe),
            stream.label || "Camera Stream",
          ),
          removeFloatingStream: (id) => window.WwvWasmBridge?.removeFloatingStream?.(id),
          updateFloatingStream: (id, updates) => window.WwvWasmBridge?.updateFloatingStream?.(id, updates?.position || null, updates?.size || null),
          setBottomPanelHeight: (bottomPanelHeight) => set({ bottomPanelHeight }),
          showErrorToast: (errorToastMessage) => set({ errorToastMessage }),
          clearErrorToast: () => set({ errorToastMessage: null }),
          setFilter: (pluginId, filterId, value) => set((state) => ({ filters: { ...state.filters, [pluginId]: { ...(state.filters[pluginId] || {}), [filterId]: value } } })),
          clearFilters: (pluginId) => set((state) => {
            const filters = { ...state.filters };
            delete filters[pluginId];
            return { filters };
          }),
          clearAllFilters: () => set({ filters: {} }),
          updatePluginSettings: (pluginId, settings) => window.WwvWasmBridge?.updatePluginSettings?.(pluginId, settings || {}),
          setPollingInterval: (pluginId, intervalMs) => window.WwvWasmBridge?.setPollingInterval?.(pluginId, intervalMs),
          updateSeederHealth: (pluginId, patch) => set((state) => ({ seederHealth: { ...state.seederHealth, [pluginId]: { ...(state.seederHealth[pluginId] || {}), ...patch } } })),
        }));
        window.WwvHostStoreBridge.setStore(hostStore);
        const useStore = hostStore;
        globalThis.__WWV_HOST__ = {
          React,
          ReactDOM,
          jsxRuntime,
          WWVPluginSDK,
          Cesium: window.Cesium,
          Resium,
          zustand,
          useStore,
          pluginManager,
          CameraStream,
        };
        const engineUrl = `${window.location.protocol}//${window.location.host}`;
        globalThis.__WWV_ENGINE_URL__ = engineUrl;
        globalThis.__WWV_WS_ENGINE_URL__ = `${window.location.protocol === "https:" ? "wss:" : "ws:"}//${window.location.host}/api/stream`;
        console.log("[HostGlobals] React and SDK injected for dynamic plugins");
      });
    }
    await this._hostGlobalsPromise;
  },

  registerPlugin(pluginId, plugin) {
    if (typeof pluginId === "string" && plugin) this.plugins.set(pluginId, plugin);
  },

  unregisterPlugin(pluginId) {
    const managed = this.plugins.get(pluginId);
    if (managed?.instance && typeof managed.instance.destroy === "function") {
      try { managed.instance.destroy(); } catch (error) { console.error("plugin destroy failed", error); }
    }
    this.plugins.delete(pluginId);
  },

  _instantiateModule(module, entry) {
    const instantiate = (candidate) => {
      if (typeof candidate !== "function") return null;
      try {
        const instance = new candidate();
        return instance && typeof instance.initialize === "function" ? instance : null;
      } catch {
        return null;
      }
    };
    if (module.default) {
      if (typeof module.default === "function") {
        const instance = new module.default();
        if (instance && typeof instance.initialize === "function") return instance;
      }
      if (typeof module.default === "object" && typeof module.default.initialize === "function") return module.default;
    }
    for (const key of Object.keys(module)) {
      const instance = instantiate(module[key]);
      if (instance) return instance;
    }
    for (const key of Object.keys(module)) {
      const candidate = module[key];
      if (candidate && typeof candidate === "object" && typeof candidate.initialize === "function") return candidate;
    }
    throw new Error(`Failed to load valid WorldPlugin from bundle: ${entry}`);
  },

  _normalizeStreamUrl(raw) {
    let normalized = String(raw || "");
    if (/^https:\/\//.test(normalized)) normalized = normalized.replace(/^https:\/\//, "wss://");
    if (/^http:\/\//.test(normalized)) normalized = normalized.replace(/^http:\/\//, "ws://");
    if (!normalized.endsWith("/stream")) normalized = `${normalized.replace(/\/+$/, "")}/stream`;
    return normalized;
  },

  _resolveExplicitStreamUrl(plugin, manifest) {
    const explicit = (typeof plugin.getServerConfig === "function" && plugin.getServerConfig()?.streamUrl)
      || manifest?.dataSource?.streamUrl
      || manifest?.streamUrl;
    return explicit ? this._normalizeStreamUrl(explicit) : "";
  },

  _resolveStreamUrl(plugin, manifest) {
    const explicit = this._resolveExplicitStreamUrl(plugin, manifest);
    if (explicit) return explicit;
    try {
      const resolved = resolveEngineUrl(plugin.id || manifest?.id || "");
      if (resolved) return this._normalizeStreamUrl(resolved);
    } catch {}
    return this._normalizeStreamUrl("wss://dataenginev2.worldwideview.dev/stream");  // lint-url: allow
  },

  _httpBaseFromStream(streamUrl) {
    return String(streamUrl || "").replace(/\/stream$/, "").replace(/^ws:\/\//, "http://").replace(/^wss:\/\//, "https://");
  },

  _context(plugin, manifest) {
    const runtime = this;
    return {
      apiBaseUrl: runtime._httpBaseFromStream(runtime._resolveStreamUrl(plugin, manifest)),
      getEngineUrl() {
        return runtime._httpBaseFromStream(runtime._resolveStreamUrl(plugin, manifest));
      },
      env: { ...(window.WWV_PLUGIN_ENV || {}) },
      edition: window.WWV_EDITION || "local",
      timeRange: runtime._timeRange(),
      onDataUpdate(entities) {
        window.WwvWasmBridge?.pluginDataUpdate?.(plugin.id, runtime._normalizeEntities(entities));
      },
      onError(error) {
        window.WwvWasmBridge?.pluginError?.(plugin.id, error?.message || String(error || "unknown plugin error"));
      },
      getPluginSettings(pluginId = plugin.id) {
        const raw = window.WwvWasmBridge?.pluginSettingsJson?.(pluginId);
        if (!raw || raw === "null") return undefined;
        try { return JSON.parse(raw); } catch { return undefined; }
      },
      isPlaybackMode() { return Boolean(window.WwvWasmBridge?.isPlaybackMode?.()); },
      getCurrentTime() { return new Date(window.WwvWasmBridge?.currentTimeMillis?.() || Date.now()); },
    };
  },

  _normalizeEntities(entities) {
    return (Array.isArray(entities) ? entities : []).map((entity) => ({
      ...entity,
      timestamp: entity?.timestamp instanceof Date ? entity.timestamp.toISOString() : entity?.timestamp,
    }));
  },

  _timeRange(value) {
    const end = Date.now();
    const start = end - 24 * 60 * 60 * 1000;
    return {
      start: value?.start ? new Date(value.start) : new Date(start),
      end: value?.end ? new Date(value.end) : new Date(end),
    };
  },

  async loadPlugin(manifest) {
    if (!manifest || typeof manifest.entry !== "string" || !manifest.entry) {
      throw new Error("Manifest does not declare an entry module");
    }
    await this._injectHostGlobals();
    const module = await import(/* webpackIgnore: true */ manifest.entry);
    const instance = this._instantiateModule(module, manifest.entry);
    if (manifest.id) instance.id = manifest.id;
    if (!instance.id || typeof instance.id !== "string") throw new Error("Plugin does not expose a valid id");
    const context = this._context(instance, manifest);
    await instance.initialize(context);
    this.plugins.set(instance.id, { instance, manifest, context });
    const serverConfig = typeof instance.getServerConfig === "function" ? instance.getServerConfig() || {} : {};
    return {
      id: instance.id,
      name: instance.name || manifest.name || instance.id,
      pollingInterval: typeof instance.getPollingInterval === "function" ? instance.getPollingInterval() : 30000,
      streamUrl: this._resolveExplicitStreamUrl(instance, manifest),
      apiBasePath: serverConfig.apiBasePath || "",
      availabilityEnabled: Boolean(serverConfig.availabilityEnabled),
    };
  },

  setPluginTimeRange(pluginId, timeRange) {
    const managed = this.plugins.get(pluginId);
    if (managed?.context) managed.context.timeRange = this._timeRange(timeRange);
  },

  async fetchPlugin(pluginId, timeRange) {
    const managed = this.plugins.get(pluginId);
    if (!managed) throw new Error(`Plugin not found: ${pluginId}`);
    if (typeof managed.instance.fetch !== "function") return [];
    return this._normalizeEntities(await managed.instance.fetch(this._timeRange(timeRange)));
  },

  renderEntity(pluginId, entity) {
    const managed = this.plugins.get(pluginId);
    if (!managed || typeof managed.instance.renderEntity !== "function") return null;
    try { return managed.instance.renderEntity(entity) || null; } catch (error) {
      console.error(`plugin renderEntity failed for ${pluginId}`, error);
      return null;
    }
  },

  getPluginInfo(pluginId) {
    const managed = this.plugins.get(pluginId);
    const plugin = managed?.instance;
    if (!plugin) return null;
    const layerConfig = typeof plugin.getLayerConfig === "function" ? plugin.getLayerConfig() : null;
    return { id: plugin.id || pluginId, name: plugin.name || pluginId, description: plugin.description || "", icon: plugin.icon || "", color: layerConfig?.color || "" };
  },

  getLayerConfig(pluginId) {
    const managed = this.plugins.get(pluginId);
    const plugin = managed?.instance;
    if (!plugin || typeof plugin.getLayerConfig !== "function") return null;
    try { return plugin.getLayerConfig() || null; } catch { return null; }
  },

  getLegend(pluginId) {
    const managed = this.plugins.get(pluginId);
    if (!managed || typeof managed.instance.getLegend !== "function") return [];
    try { return managed.instance.getLegend() || []; } catch { return []; }
  },

  getSelectionBehavior(pluginId, entity) {
    const managed = this.plugins.get(pluginId);
    const plugin = managed?.instance || managed;
    if (!plugin || typeof plugin.getSelectionBehavior !== "function") return null;
    return plugin.getSelectionBehavior(entity) || null;
  },

  getFilterDefinitions(pluginId) {
    const managed = this.plugins.get(pluginId);
    if (!managed || typeof managed.instance.getFilterDefinitions !== "function") return [];
    try { return managed.instance.getFilterDefinitions() || []; } catch { return []; }
  },

  getAlertDefinitions(pluginId) {
    const managed = this.plugins.get(pluginId);
    if (!managed || typeof managed.instance.getAlertDefinitions !== "function") return [];
    try { return managed.instance.getAlertDefinitions() || []; } catch { return []; }
  },

  _componentRoots: new WeakMap(),
  _reactRuntimePromise: null,

  async _reactRuntime() {
    if (!this._reactRuntimePromise) {
      this._reactRuntimePromise = Promise.all([
        import("./vendor/react/react.bundle.mjs"),
        import("./vendor/react/react-dom-client.bundle.mjs"),
      ]).then(([React, client]) => ({ React, createRoot: client.createRoot }));
    }
    return this._reactRuntimePromise;
  },

  requiresConfiguration(pluginId, settings) {
    if (typeof settings === "string") {
      try { settings = JSON.parse(settings); } catch { settings = undefined; }
    }
    const managed = this.plugins.get(pluginId);
    if (typeof managed?.instance?.requiresConfiguration !== "function") return false;
    try { return Boolean(managed.instance.requiresConfiguration(settings)); } catch { return false; }
  },

  hasPluginComponent(pluginId, kind) {
    const managed = this.plugins.get(pluginId);
    const method = { detail: "getDetailComponent", settings: "getSettingsComponent", bottomPanel: "getBottomPanelComponent", sidebar: "getSidebarComponent", globe: "getGlobeComponent" }[kind];
    return Boolean(method && typeof managed?.instance?.[method] === "function");
  },

  async renderPluginComponent(pluginId, kind, container, props) {
    if (typeof props === "string") {
      try { props = JSON.parse(props); } catch { props = {}; }
    }
    const managed = this.plugins.get(pluginId);
    const method = { detail: "getDetailComponent", settings: "getSettingsComponent", bottomPanel: "getBottomPanelComponent", sidebar: "getSidebarComponent", globe: "getGlobeComponent" }[kind];
    if (kind === "sidebar" && !props.plugin) props.plugin = managed?.instance;
    const Component = method && typeof managed?.instance?.[method] === "function" ? managed.instance[method]() : null;
    if (!Component || !container) return false;
    try {
      if (kind === "globe") props.viewer = window.WwvCesiumBridge?.getViewer?.() || null;
      const { React, createRoot } = await this._reactRuntime();
      class PluginErrorBoundary extends React.Component {
        constructor(props) { super(props); this.state = { hasError: false }; }
        static getDerivedStateFromError() { return { hasError: true }; }
        componentDidCatch(error) { console.error(`[PluginErrorBoundary] Plugin component '${this.props.pluginId}' crashed during render and was isolated:`, error); }
        render() { return this.state.hasError ? null : this.props.children; }
      }
      let root = this._componentRoots.get(container);
      if (!root) {
        root = createRoot(container);
        this._componentRoots.set(container, root);
      }
      root.render(React.createElement(
        PluginErrorBoundary,
        { pluginId },
        React.createElement(Component, props || {}),
      ));
      return true;
    } catch (error) {
      console.error(`plugin ${kind} component failed for ${pluginId}`, error);
      return false;
    }
  },

  unmountPluginComponent(container) {
    const root = container && this._componentRoots.get(container);
    if (!root) return;
    try { root.unmount(); } catch { /* already unmounted */ }
    this._componentRoots.delete(container);
  },

  async invokePluginTool(pluginId, rawToolName, args) {
    const managed = this.plugins.get(pluginId);
    const plugin = managed?.instance || managed;
    if (!plugin) throw new Error(`Plugin not found: ${pluginId}`);
    if (typeof plugin.executeMcpTool !== "function") {
      throw new Error(`Plugin ${pluginId} does not implement executeMcpTool`);
    }
    return await plugin.executeMcpTool(rawToolName, args || {});
  },
};


window.WwvCaptureFeedbackScreenshot = async function captureFeedbackScreenshot() {
  if (!navigator.mediaDevices?.getDisplayMedia) return;
  try {
    const stream = await navigator.mediaDevices.getDisplayMedia({ video: { preferCurrentTab: true } });
    const video = document.createElement("video");
    video.srcObject = stream;
    await video.play();
    await new Promise((resolve) => { video.onloadedmetadata = resolve; });
    await new Promise((resolve) => setTimeout(resolve, 800));
    const canvas = document.createElement("canvas");
    canvas.width = video.videoWidth;
    canvas.height = video.videoHeight;
    canvas.getContext("2d")?.drawImage(video, 0, 0, canvas.width, canvas.height);
    stream.getTracks().forEach((track) => track.stop());
    window.WwvWasmBridge?.feedbackAddScreenshot?.(canvas.toDataURL("image/jpeg", 0.9));
  } catch (error) {
    console.warn("[feedback] screen capture failed or was cancelled", error);
  }
};

import init, {
  selectEntity,
  updateCamera,
  updateFps,
  updateSeederHealth,
  setLayerFetchedAt,
  layerEntitiesJson,
  layerEnabled,
  resolveEngineUrl,
  pluginDataUpdate,
  pluginError,
  pluginSettingsJson,
  isPlaybackMode,
  currentTimeMillis,
  hostStateJson,
  globeReady,
  setMapFallback,
  setMapBaseLayer,
  setMapFallbackIfBaseLayer,
  hoverEntity,
  agentAction,
  feedbackAddScreenshot,
  addFloatingStream,
  updatePluginSettings,
  setPollingInterval,
  removeFloatingStream,
  updateFloatingStream,
} from "/wasm/wwv-web.js";

// Camera stream media lifecycle bridge. Error events do not bubble, so these
// capture-phase listeners update the Rust-generated overlay in place.
function wwvStreamContainer(target) {
  return target?.closest?.(".camera-stream__playing");
}
for (const type of ["canplay", "load"]) {
  document.addEventListener(type, (event) => {
    const container = wwvStreamContainer(event.target);
    if (!container || !/^(VIDEO|IMG|IFRAME)$/.test(event.target.tagName)) return;
    container.querySelector("[data-loading-stream]")?.classList.add("hidden");
  }, true);
}
document.addEventListener("error", (event) => {
  const container = wwvStreamContainer(event.target);
  if (!container || !/^(VIDEO|IMG|IFRAME)$/.test(event.target.tagName)) return;
  container.querySelector("[data-loading-stream]")?.classList.add("hidden");
  container.querySelector("[data-error-stream]")?.classList.remove("hidden");
}, true);


/* Direct translation of upstream ui/Tooltip.tsx behavior using event delegation
   for Rust-rendered layer badges: 300ms delayed hover/focus portal positioned
   six pixels above the target. */
(function initWwvTooltips() {
  let tooltip = null;
  let timer = null;
  let target = null;

  function hideTooltip() {
    if (timer) clearTimeout(timer);
    timer = null;
    target = null;
    if (tooltip) tooltip.remove();
    tooltip = null;
  }

  function renderTooltip() {
    if (!target || !target.isConnected) return hideTooltip();
    const rect = target.getBoundingClientRect();
    tooltip = document.createElement("div");
    tooltip.className = "wwv-tooltip-portal";
    tooltip.textContent = target.getAttribute("data-tooltip") || "";
    document.body.appendChild(tooltip);
    tooltip.style.top = `${rect.top - 6}px`;
    tooltip.style.left = `${rect.left + rect.width / 2}px`;
  }

  function scheduleTooltip(nextTarget) {
    if (target === nextTarget) return;
    hideTooltip();
    target = nextTarget;
    timer = setTimeout(renderTooltip, 300);
  }

  function targetFromEvent(event) {
    return event.target instanceof Element ? event.target.closest("[data-tooltip]") : null;
  }

  document.addEventListener("mouseover", (event) => {
    const next = targetFromEvent(event);
    if (next) scheduleTooltip(next);
  });
  document.addEventListener("mouseout", (event) => {
    if (!target) return;
    const next = event.relatedTarget instanceof Element ? event.relatedTarget.closest("[data-tooltip]") : null;
    if (next !== target) hideTooltip();
  });
  document.addEventListener("focusin", (event) => {
    const next = targetFromEvent(event);
    if (next) scheduleTooltip(next);
  });
  document.addEventListener("focusout", hideTooltip);
  window.addEventListener("scroll", hideTooltip, true);
  window.addEventListener("resize", hideTooltip);
})();

init()
  .then(() => {
    window.WwvWasmBridge = {
        selectEntity,
        updateCamera,
        updateFps,
        updateSeederHealth,
        setLayerFetchedAt,
        layerEntitiesJson,
        layerEnabled,
        resolveEngineUrl,
        pluginDataUpdate,
        pluginError,
        pluginSettingsJson,
        isPlaybackMode,
        currentTimeMillis,
        hostStateJson,
        globeReady,
        setMapFallback,
        setMapBaseLayer,
        setMapFallbackIfBaseLayer,
        hoverEntity,
        agentAction,
        feedbackAddScreenshot,
        addFloatingStream,
        updatePluginSettings,
        setPollingInterval,
        removeFloatingStream,
        updateFloatingStream,
      };
      if (window.WWV_AGENT_BUS_ENABLED === true && typeof EventSource !== "undefined") {
        const es = new EventSource("/api/agent/stream", { withCredentials: true }); // agent-bus-subscriber
        es.onmessage = (event) => {
          try { agentAction(JSON.parse(event.data)); } catch (error) { console.warn("[AgentBus] malformed message", error); }
        };
      }
  })
  .catch((error) => {
    console.error("WorldWideView Rust/WASM initialization failed", error);
  });
