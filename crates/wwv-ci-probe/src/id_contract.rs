//! Rust translation of upstream `packages/wwv-ci-probe/src/id-contract.ts`.
//!
//! Validates upstream ADR-0002 (docs/upstream/adr-0002-*.md): a seeder's
//! exported `name` field must be kebab-case
//! and (optionally) match an expected plugin id. Upstream validates this by
//! dynamically importing the compiled bundle; the Rust probe performs the
//! equivalent static check described in the package README.

use regex::Regex;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

fn kebab_re() -> &'static Regex {
    static KEBAB_RE: OnceLock<Regex> = OnceLock::new();
    KEBAB_RE.get_or_init(|| Regex::new(r"^[a-z][a-z0-9]*(-[a-z0-9]+)*$").unwrap())
}

fn name_field_re() -> &'static Regex {
    static NAME_RE: OnceLock<Regex> = OnceLock::new();
    NAME_RE.get_or_init(|| Regex::new(r#"name\s*:\s*['"]([^'"]+)['"]"#).unwrap())
}

/// `path.resolve()` equivalent: absolute path without requiring existence.
fn resolve(path: &str) -> PathBuf {
    std::path::absolute(Path::new(path)).unwrap_or_else(|_| PathBuf::from(path))
}

/// true if the contract holds; false (with stderr explanation) otherwise.
pub fn probe_id_contract(seeder_dist: &str, expect_id: Option<&str>) -> bool {
    let abs_path = resolve(seeder_dist);
    let content = match std::fs::read_to_string(&abs_path) {
        Ok(content) => content,
        Err(err) => {
            eprintln!(
                "[id-contract] failed to import {}: {err}",
                abs_path.display()
            );
            return false;
        }
    };

    if !content.contains("export default") {
        eprintln!(
            "[id-contract] {} has no default export (or export is not an object)",
            abs_path.display()
        );
        return false;
    }

    let Some(name) = name_field_re()
        .captures(&content)
        .map(|captures| captures[1].to_string())
    else {
        eprintln!("[id-contract] seeder default export missing required string field 'name'");
        return false;
    };

    if !kebab_re().is_match(&name) {
        eprintln!(
            "[id-contract] seeder name \"{name}\" is not valid kebab-case (must match {})",
            kebab_re().as_str()
        );
        return false;
    }

    if let Some(expect) = expect_id {
        if expect != name {
            eprintln!(
                "[id-contract] seeder name \"{name}\" does not match expected plugin id \"{expect}\" (ADR-0002 violation)"
            );
            return false;
        }
    }

    let suffix = if expect_id.is_some() {
        " matches expected id"
    } else {
        ""
    };
    println!("[id-contract] OK — seeder name \"{name}\"{suffix}");
    true
}
