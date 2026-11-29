//! Rust translation of upstream `scripts/extract-plugins.mjs`.
//! Writes the shared `vite.config.ts` into each `packages/wwv-plugin-*`
//! directory that declares a `worldwideview` block in package.json, so core
//! plugins can emit the `dist/frontend.mjs` bundle shape the loader expects.

use clap::Args;
use serde_json::Value;
use std::path::{Path, PathBuf};

#[derive(Args)]
pub struct ExtractArgs {}

const PACKAGES_DIR: &str = "packages";
const SKIP_PACKAGE: &str = "wwv-plugin-sdk";

/// Reads a UTF-8 JSON file, tolerating a leading BOM (matches sync.rs).
fn read_json_file(path: &Path) -> Option<Value> {
    let text = std::fs::read_to_string(path).ok()?;
    let text = text.strip_prefix('\u{FEFF}').unwrap_or(&text);
    serde_json::from_str(text).ok()
}

/// The vite config template upstream injects — verbatim apart from the entry.
fn vite_config(entry_file: &str) -> String {
    format!(
        r#"import {{ defineConfig }} from "vite";
import externalGlobals from "rollup-plugin-external-globals";

export default defineConfig({{
  build: {{
    lib: {{
      entry: "{entry_file}",
      formats: ["es"],
      fileName: () => "frontend.mjs",
    }},
    rollupOptions: {{
      external: ["react", "react-dom", "react/jsx-runtime", "@worldwideview/wwv-plugin-sdk", "cesium", "resium"],
      plugins: [
        externalGlobals({{
          "react": "globalThis.__WWV_HOST__.React",
          "react-dom": "globalThis.__WWV_HOST__.ReactDOM",
          "react/jsx-runtime": "globalThis.__WWV_HOST__.jsxRuntime",
          "@worldwideview/wwv-plugin-sdk": "globalThis.__WWV_HOST__.WWVPluginSDK",
          "cesium": "globalThis.__WWV_HOST__.Cesium",
          "resium": "globalThis.__WWV_HOST__.Resium",
        }}),
      ],
    }},
    minify: true,
    sourcemap: false,
  }},
}});
"#
    )
}

pub fn run(_args: ExtractArgs) {
    let packages_dir = PathBuf::from(PACKAGES_DIR);
    let Ok(entries) = std::fs::read_dir(&packages_dir) else {
        eprintln!("[wwv-cli] Error: could not read {PACKAGES_DIR}/");
        std::process::exit(1);
    };
    for entry in entries.flatten() {
        let dir = entry.file_name().to_string_lossy().to_string();
        if !dir.starts_with("wwv-plugin-") || dir == SKIP_PACKAGE {
            continue;
        }
        let pkg_dir = entry.path();
        if !pkg_dir.is_dir() {
            continue;
        }
        let pkg_path = pkg_dir.join("package.json");
        let Some(pkg) = read_json_file(&pkg_path) else {
            continue;
        };
        // Skip backend or utility packages without a plugin UI.
        if pkg.get("worldwideview").is_none() {
            continue;
        }
        let entry_file = if pkg_dir.join("src/index.tsx").exists() {
            "src/index.tsx"
        } else {
            "src/index.ts"
        };
        if let Err(err) = std::fs::write(pkg_dir.join("vite.config.ts"), vite_config(entry_file)) {
            eprintln!("[wwv-cli] Error writing vite.config.ts for {dir}: {err}");
            std::process::exit(1);
        }
        println!("Added vite.config.ts to {dir} (entry: {entry_file})");
    }
}
