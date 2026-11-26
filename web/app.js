window.WwvPluginRuntime = {
  plugins: new Map(),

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

  _context(plugin, manifest) {
    const runtime = this;
    return {
      apiBaseUrl: window.location.origin,
      getEngineUrl() {
        const configured = manifest?.dataSource?.streamUrl || manifest?.streamUrl || "";
        if (!configured) return window.location.origin;
        try { return new URL(configured, window.location.origin).origin; } catch { return window.location.origin; }
      },
      env: {},
      edition: "local",
      timeRange: runtime._timeRange(),
      onDataUpdate(entities) {
        window.WwvWasmBridge?.pluginDataUpdate?.(plugin.id, runtime._normalizeEntities(entities));
      },
      onError(error) {
        window.WwvWasmBridge?.pluginError?.(plugin.id, error?.message || String(error || "unknown plugin error"));
      },
      getPluginSettings() { return undefined; },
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
    const module = await import(/* webpackIgnore: true */ manifest.entry);
    const instance = this._instantiateModule(module, manifest.entry);
    if (manifest.id) instance.id = manifest.id;
    if (!instance.id || typeof instance.id !== "string") throw new Error("Plugin does not expose a valid id");
    await instance.initialize(this._context(instance, manifest));
    this.plugins.set(instance.id, { instance, manifest });
    return {
      id: instance.id,
      name: instance.name || manifest.name || instance.id,
      pollingInterval: typeof instance.getPollingInterval === "function" ? instance.getPollingInterval() : 30000,
    };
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

  getFilterDefinitions(pluginId) {
    const managed = this.plugins.get(pluginId);
    if (!managed || typeof managed.instance.getFilterDefinitions !== "function") return [];
    try { return managed.instance.getFilterDefinitions() || []; } catch { return []; }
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

import init, {
  selectEntity,
  updateCamera,
  pluginDataUpdate,
  pluginError,
  isPlaybackMode,
  currentTimeMillis,
} from "/wasm/wwv-web.js";

init()
  .then(() => {
    window.WwvWasmBridge = {
        selectEntity,
        updateCamera,
        pluginDataUpdate,
        pluginError,
        isPlaybackMode,
        currentTimeMillis,
      };
  })
  .catch((error) => {
    console.error("WorldWideView Rust/WASM initialization failed", error);
  });
