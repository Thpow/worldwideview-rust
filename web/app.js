import init, { selectEntity } from "/wasm/wwv-web.js";

init()
  .then(() => {
    window.WwvWasmBridge = { selectEntity };
  })
  .catch((error) => {
    console.error("WorldWideView Rust/WASM initialization failed", error);
  });
