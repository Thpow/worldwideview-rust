import init, { selectEntity, updateCamera } from "/wasm/wwv-web.js";

init()
  .then(() => {
    window.WwvWasmBridge = { selectEntity, updateCamera };
  })
  .catch((error) => {
    console.error("WorldWideView Rust/WASM initialization failed", error);
  });
