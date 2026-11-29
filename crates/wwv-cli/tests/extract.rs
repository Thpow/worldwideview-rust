//! Integration tests for `wwv extract` — upstream `scripts/extract-plugins.mjs`
//! port that writes the shared `vite.config.ts` into `packages/wwv-plugin-*`.

use serde_json::{json, Value};
use std::path::Path;
use std::process::{Command, Stdio};

const CLI: &str = env!("CARGO_BIN_EXE_wwv");

fn run_extract(cwd: &Path) -> (Option<i32>, String, String) {
    let output = Command::new(CLI)
        .arg("extract")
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

fn make_plugin(root: &Path, dir: &str, pkg: Value, tsx: bool) {
    let plugin_dir = root.join("packages").join(dir);
    write(
        &plugin_dir.join("package.json"),
        &serde_json::to_string(&pkg).unwrap(),
    );
    write(
        &plugin_dir.join(if tsx { "src/index.tsx" } else { "src/index.ts" }),
        "export default {}\n",
    );
}

#[test]
fn writes_config_for_plugin_dirs() {
    let tmp = tempfile::tempdir().unwrap();
    make_plugin(
        tmp.path(),
        "wwv-plugin-radar",
        json!({"name": "wwv-plugin-radar", "worldwideview": {"id": "radar"}}),
        false,
    );
    let (code, stdout, _) = run_extract(tmp.path());
    assert_eq!(code, Some(0));
    assert!(stdout.contains("Added vite.config.ts to wwv-plugin-radar (entry: src/index.ts)"));
    let config =
        std::fs::read_to_string(tmp.path().join("packages/wwv-plugin-radar/vite.config.ts"))
            .unwrap();
    assert!(config.contains("entry: \"src/index.ts\""));
    assert!(config.contains("externalGlobals"));
    assert!(config.contains("frontend.mjs"));
    assert!(config.contains("globalThis.__WWV_HOST__.WWVPluginSDK"));
}

#[test]
fn prefers_tsx_entry_when_present() {
    let tmp = tempfile::tempdir().unwrap();
    make_plugin(
        tmp.path(),
        "wwv-plugin-panel",
        json!({"name": "wwv-plugin-panel", "worldwideview": {}}),
        true,
    );
    let (code, stdout, _) = run_extract(tmp.path());
    assert_eq!(code, Some(0));
    assert!(stdout.contains("(entry: src/index.tsx)"));
    let config =
        std::fs::read_to_string(tmp.path().join("packages/wwv-plugin-panel/vite.config.ts"))
            .unwrap();
    assert!(config.contains("entry: \"src/index.tsx\""));
}

#[test]
fn skips_sdk_and_non_plugin_dirs() {
    let tmp = tempfile::tempdir().unwrap();
    make_plugin(
        tmp.path(),
        "wwv-plugin-sdk",
        json!({"name": "wwv-plugin-sdk", "worldwideview": {}}),
        false,
    );
    make_plugin(
        tmp.path(),
        "wwv-lib-aviation",
        json!({"name": "wwv-lib-aviation", "worldwideview": {}}),
        false,
    );
    make_plugin(
        tmp.path(),
        "wwv-plugin-noui",
        json!({"name": "wwv-plugin-noui"}),
        false,
    );
    let (code, stdout, _) = run_extract(tmp.path());
    assert_eq!(code, Some(0));
    assert_eq!(stdout.matches("Added vite.config.ts").count(), 0);
    for dir in ["wwv-plugin-sdk", "wwv-lib-aviation", "wwv-plugin-noui"] {
        assert!(
            !tmp.path()
                .join("packages")
                .join(dir)
                .join("vite.config.ts")
                .exists(),
            "{dir} should be skipped"
        );
    }
}

#[test]
fn missing_packages_dir_exits_nonzero() {
    let tmp = tempfile::tempdir().unwrap();
    let (code, _, stderr) = run_extract(tmp.path());
    assert_eq!(code, Some(1));
    assert!(stderr.contains("could not read packages/"));
}
