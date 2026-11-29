//! Integration tests for `wwv-probe id-contract`, exercising the real binary
//! and its upstream exit-code contract (0 pass, 1 fail, 2 fatal).

use std::path::Path;
use std::process::{Command, Stdio};

const CLI: &str = env!("CARGO_BIN_EXE_wwv-probe");

const VALID_SEEDER: &str = r#"import { setLiveSnapshot } from '@worldwideview/seeder-sdk';

async function seedaviation() {}

export default {
  name: 'aviation', // MUST match the frontend plugin id exactly (kebab-case)
  cron: '*/15 * * * *',
  fn: seedaviation,
};
"#;

fn write_fixture(dir: &Path, name: &str, content: &str) -> String {
    let path = dir.join(name);
    std::fs::write(&path, content).unwrap();
    path.to_string_lossy().to_string()
}

fn run_id_contract(args: &[&str]) -> (Option<i32>, String, String) {
    let output = Command::new(CLI)
        .arg("id-contract")
        .args(args)
        .stdin(Stdio::null())
        .output()
        .expect("failed to spawn wwv-probe");
    (
        output.status.code(),
        String::from_utf8_lossy(&output.stdout).to_string(),
        String::from_utf8_lossy(&output.stderr).to_string(),
    )
}

#[test]
fn valid_seeder_passes_without_expect() {
    let dir = tempfile::tempdir().unwrap();
    let dist = write_fixture(dir.path(), "index.mjs", VALID_SEEDER);
    let (status, stdout, _stderr) = run_id_contract(&[&dist]);
    assert_eq!(status, Some(0));
    assert!(stdout.contains("[id-contract] OK — seeder name \"aviation\""));
}

#[test]
fn valid_seeder_passes_with_matching_expect() {
    let dir = tempfile::tempdir().unwrap();
    let dist = write_fixture(dir.path(), "index.mjs", VALID_SEEDER);
    let (status, stdout, _stderr) = run_id_contract(&[&dist, "--expect", "aviation"]);
    assert_eq!(status, Some(0));
    assert!(stdout.contains("matches expected id"));
}

#[test]
fn expect_mismatch_fails_with_adr_0002_message() {
    let dir = tempfile::tempdir().unwrap();
    let dist = write_fixture(dir.path(), "index.mjs", VALID_SEEDER);
    let (status, _stdout, stderr) = run_id_contract(&[&dist, "--expect", "maritime"]);
    assert_eq!(status, Some(1));
    assert!(stderr.contains("ADR-0002 violation"));
}

#[test]
fn non_kebab_name_fails() {
    let dir = tempfile::tempdir().unwrap();
    let dist = write_fixture(
        dir.path(),
        "index.mjs",
        "export default { name: 'Aviation_Feed', cron: '*/15 * * * *', fn: seed };\n",
    );
    let (status, _stdout, stderr) = run_id_contract(&[&dist]);
    assert_eq!(status, Some(1));
    assert!(stderr.contains("not valid kebab-case"));
}

#[test]
fn missing_name_field_fails() {
    let dir = tempfile::tempdir().unwrap();
    let dist = write_fixture(
        dir.path(),
        "index.mjs",
        "export default { cron: '*/15 * * * *', fn: seed };\n",
    );
    let (status, _stdout, stderr) = run_id_contract(&[&dist]);
    assert_eq!(status, Some(1));
    assert!(stderr.contains("missing required string field 'name'"));
}

#[test]
fn missing_default_export_fails() {
    let dir = tempfile::tempdir().unwrap();
    let dist = write_fixture(dir.path(), "index.mjs", "export const x = 1;\n");
    let (status, _stdout, stderr) = run_id_contract(&[&dist]);
    assert_eq!(status, Some(1));
    assert!(stderr.contains("has no default export"));
}

#[test]
fn missing_file_fails() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("does-not-exist.mjs");
    let (status, _stdout, stderr) = run_id_contract(&[missing.to_string_lossy().as_ref()]);
    assert_eq!(status, Some(1));
    assert!(stderr.contains("failed to import"));
}
