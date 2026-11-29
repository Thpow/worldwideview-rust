//! Integration tests for `wwv create`.
//!
//! Rust translation of upstream `packages/wwv-cli/test/create.test.mjs`: the
//! tests spawn the built CLI into throwaway temp directories and assert the
//! generated file tree. No mocking — this is the real scaffold path agents and
//! humans use.

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const CLI: &str = env!("CARGO_BIN_EXE_wwv-cli");

fn run_create(cwd: &Path, args: &[&str]) -> (Option<i32>, String, String) {
    let output = Command::new(CLI)
        .arg("create")
        .args(args)
        .current_dir(cwd)
        // Empty stdin so a stray prompt (a bug) fails fast instead of hanging.
        .stdin(Stdio::null())
        .output()
        .expect("failed to spawn wwv");
    (
        output.status.code(),
        String::from_utf8_lossy(&output.stdout).to_string(),
        String::from_utf8_lossy(&output.stderr).to_string(),
    )
}

fn read_pkg(dir: &Path, segments: &[&str]) -> Value {
    let path = segments.iter().fold(dir.to_path_buf(), |mut p, s| {
        p.push(s);
        p
    });
    serde_json::from_str(&std::fs::read_to_string(path).expect("package.json unreadable"))
        .expect("package.json is not valid JSON")
}

fn read_text(dir: &Path, segments: &[&str]) -> String {
    let path = segments.iter().fold(dir.to_path_buf(), |mut p, s| {
        p.push(s);
        p
    });
    std::fs::read_to_string(path).expect("file unreadable")
}

fn exists(dir: &Path, segments: &[&str]) -> bool {
    segments
        .iter()
        .fold(dir.to_path_buf(), |mut p, s| {
            p.push(s);
            p
        })
        .exists()
}

#[test]
fn polling_plugin_frontend_only_no_seeder_no_stream_url_has_fetch() {
    let dir = tempfile::tempdir().unwrap();
    let (status, _stdout, stderr) = run_create(
        dir.path(),
        &[
            "poll-test",
            "-n",
            "Poll Test",
            "-d",
            "A polling plugin",
            "--category",
            "custom",
            "--architecture",
            "polling",
            "--render-style",
            "point",
            "--yes",
        ],
    );
    assert_eq!(status, Some(0), "stderr: {stderr}");

    let pkg = read_pkg(
        dir.path(),
        &["local-plugins", "wwv-plugin-poll-test", "package.json"],
    );
    assert_eq!(pkg["name"], "@worldwideview/wwv-plugin-poll-test");
    assert_eq!(pkg["worldwideview"]["pluginId"], "poll-test");
    assert_eq!(pkg["worldwideview"]["category"], "custom");
    assert!(
        pkg["worldwideview"].get("streamUrl").is_none(),
        "polling plugin must not declare streamUrl"
    );

    let idx = read_text(
        dir.path(),
        &["local-plugins", "wwv-plugin-poll-test", "src", "index.ts"],
    );
    assert!(idx.contains("id = 'poll-test'"));
    assert!(idx.contains("getPollingInterval(): number {\n    return 10000"));
    assert!(idx.contains("async fetch("));
    assert!(idx.contains("type: 'point'"));

    assert!(
        !exists(dir.path(), &["local-seeders"]),
        "polling plugin must not scaffold a seeder"
    );
}

#[test]
fn websocket_community_billboard_seeder_stream_url_plane_icon() {
    let dir = tempfile::tempdir().unwrap();
    let (status, _stdout, stderr) = run_create(
        dir.path(),
        &[
            "ws-comm",
            "-n",
            "WS Comm",
            "-d",
            "desc",
            "--category",
            "aviation",
            "--architecture",
            "websocket",
            "--seeder-tier",
            "community",
            "--render-style",
            "billboard",
            "--yes",
        ],
    );
    assert_eq!(status, Some(0), "stderr: {stderr}");

    let pkg = read_pkg(
        dir.path(),
        &["local-plugins", "wwv-plugin-ws-comm", "package.json"],
    );
    assert_eq!(pkg["worldwideview"]["icon"], "Plane");
    assert!(
        pkg["worldwideview"]["streamUrl"].is_string(),
        "websocket plugin must declare a streamUrl"
    );

    let seeder_base: PathBuf = dir
        .path()
        .join("local-seeders")
        .join("community")
        .join("packages")
        .join("ws-comm");
    assert!(seeder_base.join("package.json").exists());
    assert!(seeder_base.join("tsup.config.ts").exists());

    let seeder_pkg = read_pkg(
        dir.path(),
        &[
            "local-seeders",
            "community",
            "packages",
            "ws-comm",
            "package.json",
        ],
    );
    assert_eq!(seeder_pkg["name"], "@wwv-seeders/ws-comm");
    assert_eq!(seeder_pkg["main"], "dist/index.mjs");

    let seeder_idx = read_text(
        dir.path(),
        &[
            "local-seeders",
            "community",
            "packages",
            "ws-comm",
            "src",
            "index.ts",
        ],
    );
    assert!(
        seeder_idx.contains("name: 'ws-comm'"),
        "seeder name must equal the plugin id (upstream ADR-0002)"
    );
    assert!(seeder_idx.contains("cron:"));

    let idx = read_text(
        dir.path(),
        &["local-plugins", "wwv-plugin-ws-comm", "src", "index.ts"],
    );
    assert!(idx.contains("getPollingInterval(): number {\n    return 0;"));
    assert!(idx.contains("type: 'billboard'"));
    assert!(
        !idx.contains("async fetch("),
        "websocket plugin should not generate a fetch() stub"
    );
}

#[test]
fn websocket_private_model_seeder_satellite_icon() {
    let dir = tempfile::tempdir().unwrap();
    let (status, _stdout, stderr) = run_create(
        dir.path(),
        &[
            "ws-priv",
            "-n",
            "WS Priv",
            "-d",
            "desc",
            "--category",
            "space",
            "--architecture",
            "websocket",
            "--seeder-tier",
            "private",
            "--render-style",
            "model",
            "--yes",
        ],
    );
    assert_eq!(status, Some(0), "stderr: {stderr}");

    assert!(
        exists(
            dir.path(),
            &[
                "local-seeders",
                "private",
                "packages",
                "ws-priv",
                "src",
                "index.ts"
            ]
        ),
        "private seeder must land under local-seeders/private/packages/"
    );
    let pkg = read_pkg(
        dir.path(),
        &["local-plugins", "wwv-plugin-ws-priv", "package.json"],
    );
    assert_eq!(pkg["worldwideview"]["icon"], "Satellite");

    let idx = read_text(
        dir.path(),
        &["local-plugins", "wwv-plugin-ws-priv", "src", "index.ts"],
    );
    assert!(
        idx.contains("modelUrl"),
        "model render style should reference modelUrl"
    );
}

#[test]
fn core_flag_scaffolds_into_packages() {
    let dir = tempfile::tempdir().unwrap();
    let (status, _stdout, stderr) = run_create(
        dir.path(),
        &[
            "core-test",
            "--core",
            "-n",
            "Core",
            "-d",
            "desc",
            "--category",
            "custom",
            "--architecture",
            "polling",
            "--render-style",
            "point",
            "--yes",
        ],
    );
    assert_eq!(status, Some(0), "stderr: {stderr}");
    assert!(exists(
        dir.path(),
        &["packages", "wwv-plugin-core-test", "package.json"]
    ));
    assert!(!exists(
        dir.path(),
        &["local-plugins", "wwv-plugin-core-test"]
    ));
}

#[test]
fn multi_word_id_kebab_preserved_class_and_fn_strip_dashes() {
    let dir = tempfile::tempdir().unwrap();
    let (status, _stdout, stderr) = run_create(
        dir.path(),
        &[
            "multi-word-plugin",
            "-n",
            "Multi Word",
            "-d",
            "desc",
            "--category",
            "custom",
            "--architecture",
            "websocket",
            "--seeder-tier",
            "community",
            "--render-style",
            "point",
            "--yes",
        ],
    );
    assert_eq!(status, Some(0), "stderr: {stderr}");

    let idx = read_text(
        dir.path(),
        &[
            "local-plugins",
            "wwv-plugin-multi-word-plugin",
            "src",
            "index.ts",
        ],
    );
    assert!(idx.contains("class multiwordpluginPlugin"));
    assert!(idx.contains("id = 'multi-word-plugin'"));

    let seeder_idx = read_text(
        dir.path(),
        &[
            "local-seeders",
            "community",
            "packages",
            "multi-word-plugin",
            "src",
            "index.ts",
        ],
    );
    assert!(seeder_idx.contains("name: 'multi-word-plugin'"));
    assert!(seeder_idx.contains("function seedmultiwordplugin("));
}

#[test]
fn category_icon_mapping_maritime_ship_weather_cloud() {
    let dir = tempfile::tempdir().unwrap();
    let base = [
        "-d",
        "desc",
        "--architecture",
        "polling",
        "--render-style",
        "point",
        "--yes",
    ];
    let mut args = vec!["sea", "-n", "Sea", "--category", "maritime"];
    args.extend_from_slice(&base);
    let (status, _, stderr) = run_create(dir.path(), &args);
    assert_eq!(status, Some(0), "stderr: {stderr}");
    let mut args = vec!["sky", "-n", "Sky", "--category", "weather"];
    args.extend_from_slice(&base);
    let (status, _, stderr) = run_create(dir.path(), &args);
    assert_eq!(status, Some(0), "stderr: {stderr}");

    assert_eq!(
        read_pkg(
            dir.path(),
            &["local-plugins", "wwv-plugin-sea", "package.json"]
        )["worldwideview"]["icon"],
        "Ship"
    );
    assert_eq!(
        read_pkg(
            dir.path(),
            &["local-plugins", "wwv-plugin-sky", "package.json"]
        )["worldwideview"]["icon"],
        "Cloud"
    );
}

#[test]
fn yes_with_missing_required_value_fails_and_creates_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let (status, _stdout, stderr) = run_create(
        dir.path(),
        &["fail-test", "--architecture", "websocket", "--yes"],
    );
    assert_ne!(
        status,
        Some(0),
        "should fail when required values are missing"
    );
    assert!(stderr.to_lowercase().contains("missing"));
    assert!(
        !exists(dir.path(), &["local-plugins", "wwv-plugin-fail-test"]),
        "must not create a partial scaffold"
    );
}

#[test]
fn invalid_category_fails_with_clear_message() {
    let dir = tempfile::tempdir().unwrap();
    let (status, _stdout, stderr) = run_create(
        dir.path(),
        &[
            "bad-cat",
            "-n",
            "x",
            "-d",
            "y",
            "--category",
            "nonsense",
            "--architecture",
            "polling",
            "--render-style",
            "point",
            "--yes",
        ],
    );
    assert_ne!(status, Some(0));
    assert!(stderr.to_lowercase().contains("invalid --category"));
}

#[test]
fn creating_into_existing_directory_fails() {
    let dir = tempfile::tempdir().unwrap();
    let args = [
        "dup-test",
        "-n",
        "x",
        "-d",
        "y",
        "--category",
        "custom",
        "--architecture",
        "polling",
        "--render-style",
        "point",
        "--yes",
    ];
    let (status, _, stderr) = run_create(dir.path(), &args);
    assert_eq!(status, Some(0), "stderr: {stderr}");
    let (status, _, stderr) = run_create(dir.path(), &args);
    assert_ne!(status, Some(0));
    assert!(stderr.to_lowercase().contains("already exists"));
}
