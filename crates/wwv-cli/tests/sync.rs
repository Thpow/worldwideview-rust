//! Integration tests for `wwv sync` — the local plugin dev loop translated
//! from upstream `scripts/sync-local-plugins.mjs`.
//!
//! The tests build fixture `local-plugins/` trees in temp dirs and run the
//! real binary. Plugins whose `dist/frontend.mjs` is already fresh (correct
//! `.config-hash`, newer than sources) exercise the whole pipeline — discovery,
//! freshness, `plugin.json` generation, `localData` sanitization, stale-dir
//! cleanup — without needing a Node/Vite install.

use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, SystemTime};

const CLI: &str = env!("CARGO_BIN_EXE_wwv");
/// sha1 of `JSON.stringify(EXTERNAL_GLOBALS)` truncated to 12 chars — the value
/// upstream `sync-local-plugins.mjs` writes into `dist/.config-hash`.
const CONFIG_HASH: &str = "480c29e76cdc";

fn run_sync(cwd: &Path) -> (Option<i32>, String, String) {
    let output = Command::new(CLI)
        .arg("sync")
        .current_dir(cwd)
        .stdin(Stdio::null())
        .output()
        .expect("failed to spawn wwv");
    (
        output.status.code(),
        String::from_utf8_lossy(&output.stdout).to_string(),
        String::from_utf8_lossy(&output.stderr).to_string(),
    )
}

fn write(path: &Path, contents: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, contents).unwrap();
}

/// Sets a file's mtime into the past so a "fresh" dist stays freshest.
fn age_file(path: &Path, secs: u64) {
    let mtime = SystemTime::now() - Duration::from_secs(secs);
    let file = std::fs::OpenOptions::new().write(true).open(path).unwrap();
    file.set_modified(mtime).unwrap();
}

/// Creates `local-plugins/<dir>/` with a fresh `dist/frontend.mjs`.
fn make_fresh_plugin(root: &Path, dir: &str, pkg: Value) -> PathBuf {
    let plugin_dir = root.join("local-plugins").join(dir);
    write(
        &plugin_dir.join("package.json"),
        &serde_json::to_string(&pkg).unwrap(),
    );
    write(&plugin_dir.join("src/index.ts"), "export default {}\n");
    write(&plugin_dir.join("dist/frontend.mjs"), "console.log(1)\n");
    write(&plugin_dir.join("dist/.config-hash"), CONFIG_HASH);
    // Sources older than dist -> build is fresh.
    age_file(&plugin_dir.join("src/index.ts"), 600);
    age_file(&plugin_dir.join("package.json"), 600);
    plugin_dir
}

#[test]
fn empty_local_plugins_cleans_stale() {
    let tmp = tempfile::tempdir().unwrap();
    write(
        &tmp.path().join("web/plugins-local/ghost/plugin.json"),
        "{}",
    );
    let (code, stdout, _) = run_sync(tmp.path());
    assert_eq!(code, Some(0));
    assert!(stdout.contains("No local plugins found."));
    assert!(stdout.contains("Removed stale plugin: ghost"));
    assert!(!tmp.path().join("web/plugins-local/ghost").exists());
}

#[test]
fn fresh_plugin_syncs_manifest_and_bundle() {
    let tmp = tempfile::tempdir().unwrap();
    make_fresh_plugin(
        tmp.path(),
        "wwv-plugin-radar",
        json!({
            "name": "@local/wwv-plugin-radar",
            "version": "1.2.3",
            "description": "Radar layer",
            "worldwideview": {
                "id": "radar",
                "capabilities": ["data:own", "ui:panel"],
                "category": "aviation",
                "icon": "Plane"
            }
        }),
    );
    let (code, stdout, _) = run_sync(tmp.path());
    assert_eq!(code, Some(0));
    assert!(stdout.contains("1 cached"));

    let target = tmp.path().join("web/plugins-local/radar");
    assert!(target.join("frontend.mjs").exists());
    let manifest: Value =
        serde_json::from_str(&std::fs::read_to_string(target.join("plugin.json")).unwrap())
            .unwrap();
    assert_eq!(manifest["id"], "radar");
    assert_eq!(manifest["name"], "@local/wwv-plugin-radar");
    assert_eq!(manifest["version"], "1.2.3");
    assert_eq!(manifest["description"], "Radar layer");
    assert_eq!(manifest["type"], "data-layer");
    assert_eq!(manifest["format"], "bundle");
    assert_eq!(manifest["trust"], "unverified");
    assert_eq!(manifest["capabilities"], json!(["data:own", "ui:panel"]));
    assert_eq!(manifest["category"], "aviation");
    assert_eq!(manifest["icon"], "Plane");
    assert_eq!(manifest["entry"], "/plugins-local/radar/frontend.mjs");
}

#[test]
fn public_name_falls_back_to_dir_without_wwv_prefix() {
    let tmp = tempfile::tempdir().unwrap();
    make_fresh_plugin(
        tmp.path(),
        "wwv-plugin-thermal",
        json!({
            "name": "wwv-plugin-thermal",
            "version": "0.1.0",
            "worldwideview": {}
        }),
    );
    let (code, _, _) = run_sync(tmp.path());
    assert_eq!(code, Some(0));
    // No manifest.id -> dir minus the wwv-plugin- prefix.
    assert!(tmp
        .path()
        .join("web/plugins-local/thermal/frontend.mjs")
        .exists());
}

#[test]
fn local_data_is_sanitized_in_generated_manifest() {
    let tmp = tempfile::tempdir().unwrap();
    make_fresh_plugin(
        tmp.path(),
        "wwv-plugin-mixed",
        json!({
            "name": "wwv-plugin-mixed",
            "version": "0.1.0",
            "worldwideview": {
                "id": "mixed",
                "localData": [
                    { "type": "geojson", "path": "/data/ok.geojson" },
                    { "type": "route", "path": "/data/route.json" },
                    { "type": "geojson", "path": "../escape.geojson" },
                    { "type": "geojson", "path": "relative.geojson" },
                    { "type": "http", "path": "/data/evil.json" },
                    "not-an-object",
                    { "type": "geojson" }
                ]
            }
        }),
    );
    let (code, _, _) = run_sync(tmp.path());
    assert_eq!(code, Some(0));
    let manifest: Value = serde_json::from_str(
        &std::fs::read_to_string(tmp.path().join("web/plugins-local/mixed/plugin.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(
        manifest["localData"],
        json!([
            { "type": "geojson", "path": "/data/ok.geojson" },
            { "type": "route", "path": "/data/route.json" }
        ])
    );
}

#[test]
fn stale_output_dirs_removed_for_missing_plugins() {
    let tmp = tempfile::tempdir().unwrap();
    make_fresh_plugin(
        tmp.path(),
        "wwv-plugin-live",
        json!({
            "name": "wwv-plugin-live",
            "version": "0.1.0",
            "worldwideview": { "id": "live" }
        }),
    );
    write(&tmp.path().join("web/plugins-local/old/plugin.json"), "{}");
    let (code, stdout, _) = run_sync(tmp.path());
    assert_eq!(code, Some(0));
    assert!(tmp.path().join("web/plugins-local/live").exists());
    assert!(!tmp.path().join("web/plugins-local/old").exists());
    assert!(stdout.contains("Removed stale plugin: old"));
}

#[test]
fn dirs_without_manifest_block_are_ignored() {
    let tmp = tempfile::tempdir().unwrap();
    write(
        &tmp.path().join("local-plugins/random-lib/package.json"),
        &serde_json::to_string(&json!({"name": "random-lib", "version": "1.0.0"})).unwrap(),
    );
    write(
        &tmp.path().join("local-plugins/.hidden/package.json"),
        &serde_json::to_string(&json!({"name": "x", "worldwideview": {}})).unwrap(),
    );
    let (code, stdout, _) = run_sync(tmp.path());
    assert_eq!(code, Some(0));
    assert!(stdout.contains("No local plugins found."));
    assert!(!tmp.path().join("web/plugins-local/random-lib").exists());
    assert!(!tmp.path().join("web/plugins-local/.hidden").exists());
}

#[test]
fn stale_dist_triggers_build_path_and_fails_cleanly_without_vite() {
    // With a missing/outdated dist the sync attempts a real Vite build. On a
    // machine without npx/vite (or in CI) that must fail the single plugin
    // without taking down the rest of the pipeline.
    let tmp = tempfile::tempdir().unwrap();
    let dir = make_fresh_plugin(
        tmp.path(),
        "wwv-plugin-stale",
        json!({
            "name": "wwv-plugin-stale",
            "version": "0.1.0",
            "worldwideview": { "id": "stale" }
        }),
    );
    // Source newer than dist -> not fresh -> build attempted. Age the dist
    // explicitly: write-order mtimes can collide on CI filesystems.
    std::fs::write(dir.join("src/index.ts"), "export default 2\n").unwrap();
    age_file(&dir.join("dist/frontend.mjs"), 600);
    // Remove node/npm from PATH so the build cannot succeed.
    let (code, stdout, stderr) = {
        let output = Command::new(CLI)
            .arg("sync")
            .current_dir(tmp.path())
            .stdin(Stdio::null())
            .env("PATH", tmp.path())
            .output()
            .expect("failed to spawn wwv");
        (
            output.status.code(),
            String::from_utf8_lossy(&output.stdout).to_string(),
            String::from_utf8_lossy(&output.stderr).to_string(),
        )
    };
    assert_eq!(code, Some(0));
    assert!(
        stdout.contains("Building stale") || stderr.contains("Building stale"),
        "expected build attempt log; stdout={stdout} stderr={stderr}"
    );
    assert!(
        stdout.contains("1 failed") || stderr.contains("Build failed"),
        "expected failed build; stdout={stdout} stderr={stderr}"
    );
}
