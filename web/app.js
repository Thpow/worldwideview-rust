import init from "/wasm/wwv-web.js";

init().catch((error) => {
  console.error("WorldWideView Rust/WASM initialization failed", error);
});
