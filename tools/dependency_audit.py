#!/usr/bin/env python3
"""Dependency audit + SBOM wrapper for the wwv workspace.

Runs `cargo deny check` (advisories, license allowlist, source
restrictions from deny.toml) and optionally emits a CycloneDX SBOM via
`cargo sbom`. Install prerequisites once:

    cargo install cargo-deny cargo-sbom --locked

Usage:
    python3 tools/dependency_audit.py            # advisories+licenses+sources
    python3 tools/dependency_audit.py --sbom sbom.json
"""
import argparse, json, shutil, subprocess, sys

p = argparse.ArgumentParser()
p.add_argument("--sbom", metavar="PATH", help="also write a CycloneDX SBOM to PATH")
a = p.parse_args()

if shutil.which("cargo-deny") is None and shutil.which("cargo") is None:
    print("cargo not found on PATH", file=sys.stderr)
    sys.exit(2)

deny = subprocess.run(
    ["cargo", "deny", "check"],
    capture_output=True,
    text=True,
    encoding="utf-8",
    errors="replace",
)
sys.stdout.write(deny.stdout or "")
sys.stderr.write(deny.stderr or "")
if deny.returncode != 0:
    if "no such command" in deny.stderr or "not recognized" in deny.stderr:
        print(
            "cargo-deny missing: cargo install cargo-deny --locked",
            file=sys.stderr,
        )
    sys.exit(deny.returncode)

if a.sbom:
    sbom = subprocess.run(
        ["cargo", "sbom", "--output-format", "cyclone_dx_json_1_6"],
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
    )
    if sbom.returncode != 0:
        sys.stderr.write(sbom.stderr or "")
        print(
            "cargo-sbom missing or failed: cargo install cargo-sbom --locked",
            file=sys.stderr,
        )
        sys.exit(sbom.returncode)
    with open(a.sbom, "w", encoding="utf-8") as fh:
        fh.write(sbom.stdout)
    print(json.dumps({"sbom": a.sbom}))
