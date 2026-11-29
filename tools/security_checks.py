#!/usr/bin/env python3
"""Run every security check script present in tools/ in one command.

Each known check (secret scan, error-echo ratchet lint, innerHTML escape
ratchet lint, and the live security smoke) is executed in order. Scripts
that do not exist in the current tree are reported as skipped so this
runner works on any branch regardless of which tooling PRs have merged.

Usage:
    python3 tools/security_checks.py            # static checks only
    python3 tools/security_checks.py --url http://127.0.0.1:8080
        # also run security_smoke.py against a live server
"""

from __future__ import annotations

import argparse
import subprocess
import sys
from pathlib import Path

TOOLS_DIR = Path(__file__).resolve().parent

# name -> (script, extra argv appended when --url is given)
STATIC_CHECKS = [
    ("secret-scan", "secret_scan.py"),
    ("redaction-lint", "redaction_lint.py"),
    ("escape-lint", "escape_lint.py"),
]


def run(name: str, argv: list[str]) -> bool:
    print(f"--- {name}: {' '.join(argv)}")
    result = subprocess.run(argv, cwd=TOOLS_DIR.parent)
    status = "PASS" if result.returncode == 0 else "FAIL"
    print(f"--- {name}: {status}\n")
    return result.returncode == 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--url", help="live server URL for security_smoke.py")
    args = parser.parse_args()

    failed = False
    for name, script in STATIC_CHECKS:
        path = TOOLS_DIR / script
        if not path.exists():
            print(f"--- {name}: SKIP ({script} not in this tree)\n")
            continue
        if not run(name, [sys.executable, str(path)]):
            failed = True

    if args.url:
        smoke = TOOLS_DIR / "security_smoke.py"
        if smoke.exists():
            if not run("security-smoke", [sys.executable, str(smoke), "--url", args.url]):
                failed = True
        else:
            print("--- security-smoke: SKIP (security_smoke.py not in this tree)\n")

    print("=== security checks:", "FAIL" if failed else "PASS")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
