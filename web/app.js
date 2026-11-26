window.WwvPluginRuntime = {
  plugins: new Map(),
  registerPlugin(pluginId, plugin) {
    if (typeof pluginId === "string" && plugin) this.plugins.set(pluginId, plugin);
  },
  unregisterPlugin(pluginId) {
    this.plugins.delete(pluginId);
  },
  async invokePluginTool(pluginId, rawToolName, args) {
    const plugin = this.plugins.get(pluginId);
    if (!plugin) throw new Error(`Plugin not found: ${pluginId}`);
    if (typeof plugin.executeMcpTool !== "function") {
      throw new Error(`Plugin ${pluginId} does not implement executeMcpTool`);
    }
    return await plugin.executeMcpTool(rawToolName, args || {});
  },
};

import init, { selectEntity, updateCamera } from "/wasm/wwv-web.js";

init()
  .then(() => {
    window.WwvWasmBridge = { selectEntity, updateCamera };
  })
  .catch((error) => {
    console.error("WorldWideView Rust/WASM initialization failed", error);
  });
