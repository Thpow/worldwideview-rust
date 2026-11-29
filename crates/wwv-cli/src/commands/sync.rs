//! Rust translation of upstream `scripts/sync-local-plugins.mjs`.
//! Scans `local-plugins/`, builds each plugin's frontend bundle via Vite, and
//! hydrates `web/plugins-local/` for the dev server's marketplace `load` and
//! `sideload` routes (the Rust port's equivalent of upstream `public/plugins-local/`).

use clap::Args;
use serde_json::{json, Map, Value};
use sha1::{Digest, Sha1};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::thread;
use std::time::SystemTime;

#[derive(Args)]
pub struct SyncArgs {}

const LOCAL_PLUGINS_DIR: &str = "local-plugins";
const OUTPUT_DIR: &str = "web/plugins-local";

/// External globals — must match upstream `extract-plugins.mjs`/`sync-local-plugins.mjs`.
const EXTERNAL_GLOBALS: [(&str, &str); 6] = [
    ("react", "globalThis.__WWV_HOST__.React"),
    ("react-dom", "globalThis.__WWV_HOST__.ReactDOM"),
    ("react/jsx-runtime", "globalThis.__WWV_HOST__.jsxRuntime"),
    (
        "@worldwideview/wwv-plugin-sdk",
        "globalThis.__WWV_HOST__.WWVPluginSDK",
    ),
    ("cesium", "globalThis.__WWV_HOST__.Cesium"),
    ("resium", "globalThis.__WWV_HOST__.Resium"),
];

/// Hash of the build config — written to `dist/.config-hash` after each build.
/// `is_build_fresh` checks this so any EXTERNAL_GLOBALS change forces a rebuild.
fn config_hash() -> String {
    // Must equal crypto.createHash("sha1").update(JSON.stringify(EXTERNAL_GLOBALS)).
    let json = format!(
        "{{{}}}",
        EXTERNAL_GLOBALS
            .iter()
            .map(|(k, v)| format!(
                "{}:{}",
                serde_json::to_string(k).unwrap(),
                serde_json::to_string(v).unwrap()
            ))
            .collect::<Vec<_>>()
            .join(",")
    );
    let hex = hex_encode(&Sha1::digest(json.as_bytes()));
    hex[..12].to_string()
}

fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Reads a UTF-8 JSON file, tolerating a leading BOM (matches upstream
/// `readJsonFile` — Windows editors occasionally emit BOMs into package.json).
fn read_json_file(path: &Path) -> Option<Value> {
    let text = std::fs::read_to_string(path).ok()?;
    let text = text.strip_prefix('\u{FEFF}').unwrap_or(&text);
    serde_json::from_str(text).ok()
}

struct LocalPlugin {
    dir: String,
    manifest: Value,
    pkg: Value,
    plugin_dir: PathBuf,
}

/// Finds all directories in `local-plugins/` containing a `package.json`
/// with a `worldwideview` manifest block.
fn discover_local_plugins() -> Vec<LocalPlugin> {
    let root = Path::new(LOCAL_PLUGINS_DIR);
    let Ok(entries) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    let mut plugins = Vec::new();
    for entry in entries.flatten() {
        let dir = entry.file_name().to_string_lossy().to_string();
        if dir.starts_with('.') {
            continue;
        }
        let plugin_dir = entry.path();
        if !plugin_dir.is_dir() {
            continue;
        }
        let pkg_path = plugin_dir.join("package.json");
        let Some(pkg) = read_json_file(&pkg_path) else {
            continue;
        };
        let Some(manifest_raw) = pkg.get("worldwideview").cloned() else {
            continue;
        };
        let mut manifest = manifest_raw;
        manifest["version"] = pkg.get("version").cloned().unwrap_or(Value::Null);
        manifest["name"] = pkg.get("name").cloned().unwrap_or(Value::Null);
        manifest["description"] = pkg.get("description").cloned().unwrap_or(Value::Null);
        plugins.push(LocalPlugin {
            dir,
            manifest,
            pkg,
            plugin_dir,
        });
    }
    plugins
}

/// Resolves the TypeScript source entry file for a plugin.
///
/// Resolution order (matches upstream):
/// 1. `worldwideview.dev_entry`
/// 2. `pkg.types` if it points to a .ts/.tsx source (not .d.ts)
/// 3. `pkg.source`
/// 4. Heuristic: src/index.ts → src/index.tsx → index.ts → index.tsx
fn resolve_plugin_entry(plugin_dir: &Path, manifest: &Value, pkg: &Value) -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Some(dev_entry) = manifest.get("dev_entry").and_then(Value::as_str) {
        candidates.push(plugin_dir.join(dev_entry));
    }
    if let Some(types) = pkg.get("types").and_then(Value::as_str) {
        if !types.ends_with(".d.ts") {
            candidates.push(plugin_dir.join(types));
        }
    }
    if let Some(source) = pkg.get("source").and_then(Value::as_str) {
        candidates.push(plugin_dir.join(source));
    }
    for rel in ["src/index.ts", "src/index.tsx", "index.ts", "index.tsx"] {
        candidates.push(plugin_dir.join(rel));
    }
    candidates.into_iter().find(|f| f.exists())
}

const SKIP_DIRS: [&str; 5] = ["dist", "node_modules", ".git", ".turbo", ".vite"];

/// Newest mtime (ms since epoch) across a plugin's source files.
/// Skips build/output dirs and dotfiles other than `.env`.
fn latest_source_mtime(root_dir: &Path) -> u64 {
    fn walk(dir: &Path, newest: &mut u64) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with('.') && name != ".env" {
                continue;
            }
            if SKIP_DIRS.contains(&name.as_str()) {
                continue;
            }
            let path = entry.path();
            if path.is_dir() {
                walk(&path, newest);
            } else if path.is_file() {
                if let Ok(meta) = entry.metadata() {
                    if let Ok(mtime) = meta.modified() {
                        if let Ok(ms) = mtime.duration_since(SystemTime::UNIX_EPOCH) {
                            let ms = ms.as_millis() as u64;
                            if ms > *newest {
                                *newest = ms;
                            }
                        }
                    }
                }
            }
        }
    }
    let mut newest = 0;
    walk(root_dir, &mut newest);
    newest
}

fn mtime_ms(path: &Path) -> u64 {
    std::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// True if `dist/frontend.mjs` is newer than every source file AND was built
/// with the current EXTERNAL_GLOBALS config.
fn is_build_fresh(plugin_dir: &Path) -> bool {
    let dist_file = plugin_dir.join("dist").join("frontend.mjs");
    if !dist_file.exists() {
        return false;
    }
    let hash_file = plugin_dir.join("dist").join(".config-hash");
    let Ok(hash) = std::fs::read_to_string(&hash_file) else {
        return false;
    };
    if hash.trim() != config_hash() {
        return false;
    }
    mtime_ms(&dist_file) >= latest_source_mtime(plugin_dir)
}

/// `npm`/`npx` are `.cmd` shims on Windows, so route through `cmd /c` there.
fn npm_bin(bin: &str, args: &[&str]) -> Command {
    #[cfg(windows)]
    {
        let mut command = Command::new("cmd");
        command.arg("/c").arg(bin).args(args);
        command
    }
    #[cfg(not(windows))]
    {
        let mut command = Command::new(bin);
        command.args(args);
        command
    }
}

/// Installs a plugin's bundleable dependencies (non-`workspace:*`) into its own
/// `node_modules/` via a clean temp-dir package.json, matching upstream.
fn ensure_plugin_deps(plugin_dir: &Path, pkg: &Value) {
    let Some(deps) = pkg.get("dependencies").and_then(Value::as_object) else {
        return;
    };
    let bundleable: Vec<(&String, &Value)> = deps
        .iter()
        .filter(|(_, v)| !v.as_str().unwrap_or_default().starts_with("workspace:"))
        .collect();
    if bundleable.is_empty() {
        return;
    }
    let missing: Vec<(&String, &Value)> = bundleable
        .into_iter()
        .filter(|(dep, _)| !plugin_dir.join("node_modules").join(dep).exists())
        .collect();
    if missing.is_empty() {
        return;
    }
    let tmp_dir = std::env::temp_dir().join(format!(
        "wwv-plugin-deps-{}",
        plugin_dir.file_name().unwrap_or_default().to_string_lossy()
    ));
    let _ = std::fs::create_dir_all(&tmp_dir);
    let tmp_pkg = json!({
        "name": "tmp",
        "version": "0.0.0",
        "dependencies": missing
            .iter()
            .map(|(k, v)| ((*k).clone(), (*v).clone()))
            .collect::<Map<_, _>>(),
    });
    let _ = std::fs::write(
        tmp_dir.join("package.json"),
        serde_json::to_string(&tmp_pkg).unwrap_or_default(),
    );
    let output = npm_bin(
        "npm",
        &[
            "install",
            "--no-fund",
            "--ignore-scripts",
            "--no-package-lock",
        ],
    )
    .current_dir(&tmp_dir)
    .output();
    match output {
        Ok(out) if out.status.success() => {
            let nm_src = tmp_dir.join("node_modules");
            let nm_dest = plugin_dir.join("node_modules");
            let _ = std::fs::create_dir_all(&nm_dest);
            copy_missing(&nm_src, &nm_dest);
        }
        Ok(out) => {
            eprintln!(
                "[sync] \u{26a0} Could not auto-install deps for {}: {}",
                plugin_dir.file_name().unwrap_or_default().to_string_lossy(),
                String::from_utf8_lossy(&out.stderr).trim()
            );
        }
        Err(err) => {
            eprintln!(
                "[sync] \u{26a0} Could not auto-install deps for {}: {err}",
                plugin_dir.file_name().unwrap_or_default().to_string_lossy()
            );
        }
    }
}

/// `fs.cpSync(src, dest, { recursive: true, force: false, errorOnExist: false })`.
fn copy_missing(src: &Path, dest: &Path) {
    let Ok(entries) = std::fs::read_dir(src) else {
        return;
    };
    for entry in entries.flatten() {
        let from = entry.path();
        let to = dest.join(entry.file_name());
        if from.is_dir() {
            if to.exists() {
                copy_missing(&from, &to);
            } else {
                let _ = std::fs::create_dir_all(&to);
                copy_missing(&from, &to);
            }
        } else if !to.exists() {
            let _ = std::fs::copy(&from, &to);
        }
    }
}

/// Vite config generated per plugin, mirroring the inline `build()` options in
/// upstream `sync-local-plugins.mjs` (host-redirect synthetics, externals,
/// process-env rewrite, `"use client"` banner). Written under the plugin dir
/// so bare imports resolve through the repo's node_modules, then deleted.
fn write_vite_config(plugin_dir: &Path, entry: &Path, dist: &Path) -> std::io::Result<PathBuf> {
    let globals_entries = EXTERNAL_GLOBALS
        .iter()
        .map(|(k, v)| format!("    {}: \"{v}\",", serde_json::to_string(k).unwrap()))
        .collect::<Vec<_>>()
        .join("\n");
    let externals = EXTERNAL_GLOBALS
        .iter()
        .map(|(k, _)| serde_json::to_string(k).unwrap())
        .collect::<Vec<_>>()
        .join(", ");
    let config = format!(
        r#"import {{ defineConfig }} from "vite";
import externalGlobals from "rollup-plugin-external-globals";

const EXTERNAL_GLOBALS = {{
{globals_entries}
}};

const HOST_MODULE_SYNTHETICS = {{
    "@/core/state/store": `export const useStore = globalThis.__WWV_HOST__.useStore;`,
    "@/core/plugins/PluginManager": `export const pluginManager = globalThis.__WWV_HOST__.pluginManager;`,
    "@/components/video/CameraStream": `export const CameraStream = globalThis.__WWV_HOST__.CameraStream;`,
    "zustand": `
        const zustand = globalThis.__WWV_HOST__.zustand || {{}};
        export default zustand;
        export const {{ create, createStore }} = zustand;
    `,
}};

function wwvHostRedirectPlugin() {{
    return {{
        name: "wwv-host-redirect",
        enforce: "pre",
        resolveId(id) {{
            if (id in HOST_MODULE_SYNTHETICS) return `\0${{id}}`;
            return null;
        }},
        load(id) {{
            if (!id.startsWith("\0")) return null;
            const originalId = id.slice(1);
            return HOST_MODULE_SYNTHETICS[originalId] ?? null;
        }},
    }};
}}

export default defineConfig({{
    root: {root},
    publicDir: false,
    logLevel: "warn",
    plugins: [wwvHostRedirectPlugin()],
    build: {{
        lib: {{
            entry: {entry},
            formats: ["es"],
            fileName: () => "frontend.mjs",
        }},
        outDir: {dist},
        emptyOutDir: true,
        rollupOptions: {{
            external: [{externals}],
            output: {{
                globals: EXTERNAL_GLOBALS,
                inlineDynamicImports: true,
                banner: '"use client";',
            }},
            plugins: [
                {{
                    name: "replace-process-env",
                    transform(code) {{
                        if (!code.includes("process.env.NODE_ENV")) return null;
                        return {{
                            code: code.replace(/process\.env\.NODE_ENV/g, '"production"'),
                            map: null,
                        }};
                    }},
                }},
                externalGlobals(EXTERNAL_GLOBALS),
            ],
            onwarn(warning, warn) {{
                if (warning.code === "MODULE_LEVEL_DIRECTIVE" && warning.message.includes('"use client"')) {{
                    return;
                }}
                if (warning.code === "SOURCEMAP_ERROR") {{
                    return;
                }}
                warn(warning);
            }},
        }},
        minify: false,
        sourcemap: true,
    }},
}});
"#,
        root = serde_json::to_string(&std::env::current_dir()?.to_string_lossy()).unwrap(),
        entry = serde_json::to_string(&entry.to_string_lossy()).unwrap(),
        dist = serde_json::to_string(&dist.to_string_lossy()).unwrap(),
    );
    let path = plugin_dir.join(".wwv-sync-vite.config.mjs");
    std::fs::write(&path, config)?;
    Ok(path)
}

enum BuildOutcome {
    Fresh,
    Built,
    Failed,
}

/// Builds one plugin's `dist/frontend.mjs`. Returns `Fresh` when the existing
/// bundle is still valid, `Built` on a successful Vite run, `Failed` otherwise.
fn build_plugin(plugin: &LocalPlugin) -> BuildOutcome {
    if is_build_fresh(&plugin.plugin_dir) {
        return BuildOutcome::Fresh;
    }
    ensure_plugin_deps(&plugin.plugin_dir, &plugin.pkg);
    let Some(entry) = resolve_plugin_entry(&plugin.plugin_dir, &plugin.manifest, &plugin.pkg)
    else {
        eprintln!(
            "[sync] \u{26a0} No entry file found for {}, skipping",
            plugin.dir
        );
        return BuildOutcome::Failed;
    };
    let display = plugin
        .manifest
        .get("id")
        .and_then(Value::as_str)
        .unwrap_or(&plugin.dir);
    println!("[sync] \u{1f528} Building {display}...");
    let dist = plugin.plugin_dir.join("dist");
    let config_path = match write_vite_config(&plugin.plugin_dir, &entry, &dist) {
        Ok(p) => p,
        Err(err) => {
            eprintln!("[sync] \u{274c} Build failed for {}: {err}", plugin.dir);
            return BuildOutcome::Failed;
        }
    };
    let output = npm_bin(
        "npx",
        &["vite", "build", "--config", &config_path.to_string_lossy()],
    )
    .output();
    let _ = std::fs::remove_file(&config_path);
    match output {
        Ok(out) if out.status.success() => {
            let _ = std::fs::write(dist.join(".config-hash"), config_hash());
            BuildOutcome::Built
        }
        Ok(out) => {
            eprintln!(
                "[sync] \u{274c} Build failed for {}: {}",
                plugin.dir,
                String::from_utf8_lossy(&out.stderr).trim()
            );
            BuildOutcome::Failed
        }
        Err(err) => {
            eprintln!("[sync] \u{274c} Build failed for {}: {err}", plugin.dir);
            BuildOutcome::Failed
        }
    }
}

/// Copies a built plugin into `web/plugins-local/<name>/` and writes the
/// `plugin.json` manifest consumed by the server's `load`/`sideload` routes.
fn sync_to_public(plugin: &LocalPlugin, quiet: bool) {
    let public_name = plugin
        .manifest
        .get("id")
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| plugin.dir.replace("wwv-plugin-", ""));
    let target_dir = Path::new(OUTPUT_DIR).join(&public_name);
    let dist_dir = plugin.plugin_dir.join("dist");
    let dist_file = dist_dir.join("frontend.mjs");
    if !dist_file.exists() {
        eprintln!("[sync] \u{26a0} No dist for {}, skipping sync", plugin.dir);
        return;
    }
    let _ = std::fs::create_dir_all(&target_dir);
    let _ = std::fs::copy(&dist_file, target_dir.join("frontend.mjs"));
    let dist_map = dist_dir.join("frontend.mjs.map");
    if dist_map.exists() {
        let _ = std::fs::copy(&dist_map, target_dir.join("frontend.mjs.map"));
    }
    if let Ok(entries) = std::fs::read_dir(&dist_dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.ends_with(".css") {
                let _ = std::fs::copy(entry.path(), target_dir.join(&name));
            }
        }
    }

    let manifest = &plugin.manifest;
    let get = |key: &str, default: Value| manifest.get(key).cloned().unwrap_or(default);
    let mut plugin_json = json!({
        "id": get("id", json!(public_name)),
        "name": get("name", json!(public_name)),
        "version": get("version", json!("0.0.0")),
        "description": get("description", json!("")),
        "type": get("type", json!("data-layer")),
        "format": "bundle",
        "trust": "unverified",
        "capabilities": get("capabilities", json!(["data:own"])),
        "category": get("category", json!("custom")),
        "icon": get("icon", json!("Box")),
        "entry": format!("/plugins-local/{public_name}/frontend.mjs"),
    });
    // Carry localData declarations into the generated manifest so the
    // server-side LocalDataSource registry can discover them — filtered to
    // safe, well-typed entries only (no absolute-URL SSRF or path traversal).
    if let Some(local_data) = manifest.get("localData").and_then(Value::as_array) {
        let filtered: Vec<Value> = local_data
            .iter()
            .filter(|entry| {
                entry.is_object()
                    && matches!(
                        entry.get("type").and_then(Value::as_str),
                        Some("geojson") | Some("route")
                    )
                    && entry
                        .get("path")
                        .and_then(Value::as_str)
                        .is_some_and(|p| p.starts_with('/') && !p.contains(".."))
            })
            .cloned()
            .collect();
        plugin_json["localData"] = json!(filtered);
    }
    let _ = std::fs::write(
        target_dir.join("plugin.json"),
        serde_json::to_string_pretty(&plugin_json).unwrap_or_default(),
    );
    if !quiet {
        println!("[sync] \u{2705} {public_name} \u{2192} web/plugins-local/{public_name}/");
    }
}

/// Removes `web/plugins-local/` dirs that no longer exist in `local-plugins/`.
fn clean_stale(active_ids: &[String]) {
    let Ok(entries) = std::fs::read_dir(OUTPUT_DIR) else {
        return;
    };
    for entry in entries.flatten() {
        let dir = entry.file_name().to_string_lossy().to_string();
        if !active_ids.contains(&dir) {
            let _ = std::fs::remove_dir_all(entry.path());
            println!("[sync] \u{1f5d1}  Removed stale plugin: {dir}");
        }
    }
}

#[derive(Default)]
pub struct SyncStats {
    pub built: usize,
    pub cached: usize,
    pub failed: usize,
}

/// `runWithConcurrency` — upstream caps Vite builds at min(plugins, 4) to keep
/// wall-clock low without thrashing the rest of the dev environment.
pub fn sync_all() -> SyncStats {
    let plugins = discover_local_plugins();
    if plugins.is_empty() {
        println!("[sync] No local plugins found.");
        clean_stale(&[]);
        return SyncStats::default();
    }
    let concurrency = plugins.len().clamp(1, 4);
    println!(
        "[sync] Found {} local plugin(s); building with concurrency={concurrency}",
        plugins.len()
    );
    let started = std::time::Instant::now();

    let cursor = AtomicUsize::new(0);
    let outcomes: Vec<Mutex<Option<BuildOutcome>>> =
        plugins.iter().map(|_| Mutex::new(None)).collect();
    thread::scope(|scope| {
        for _ in 0..concurrency {
            scope.spawn(|| loop {
                let i = cursor.fetch_add(1, Ordering::Relaxed);
                if i >= plugins.len() {
                    return;
                }
                let outcome = build_plugin(&plugins[i]);
                *outcomes[i].lock().unwrap() = Some(outcome);
            });
        }
    });

    let mut stats = SyncStats::default();
    for (plugin, outcome) in plugins.iter().zip(outcomes.iter()) {
        let outcome = outcome.lock().unwrap().take();
        match outcome {
            Some(BuildOutcome::Fresh) => {
                stats.cached += 1;
                sync_to_public(plugin, true);
            }
            Some(BuildOutcome::Built) => {
                stats.built += 1;
                sync_to_public(plugin, false);
            }
            _ => stats.failed += 1,
        }
    }
    println!(
        "[sync] Done in {:.1}s ({} built, {} cached{})",
        started.elapsed().as_secs_f64(),
        stats.built,
        stats.cached,
        if stats.failed > 0 {
            format!(", {} failed", stats.failed)
        } else {
            String::new()
        }
    );

    let active_ids: Vec<String> = plugins
        .iter()
        .map(|p| {
            p.manifest
                .get("id")
                .and_then(Value::as_str)
                .map(str::to_string)
                .unwrap_or_else(|| p.dir.replace("wwv-plugin-", ""))
        })
        .collect();
    clean_stale(&active_ids);
    stats
}

pub fn run(_args: SyncArgs) {
    sync_all();
}
