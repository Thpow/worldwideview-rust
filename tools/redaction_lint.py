#!/usr/bin/env python3
"""Ratchet lint: raw error text must not reach HTTP responses or client
payloads. Known findings (R1-R7 in docs/secret-redaction-audit.md) live in
tools/redaction_lint.allow as sha256(file + line-content); any NEW echo site
fails --check until fixed or explicitly baselined.

Usage:
  python3 tools/redaction_lint.py            # report findings vs baseline
  python3 tools/redaction_lint.py --check    # exit 1 on unlisted findings
  python3 tools/redaction_lint.py --update   # regenerate baseline
"""
import hashlib
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
ALLOW = ROOT / "tools" / "redaction_lint.allow"
SRC_GLOBS = ["crates/*/src/**/*.rs"]

# Error text escaping into an HTTP response or broadcast payload. The
# bounded [\s\S] windows make multi-line `error(...)` calls matchable while
# avoiding runaway matches across statements.
ECHO_RE = re.compile(
    r"\berror\s*\([\s\S]{0,200}?&?\s*(?:err|e|error)\.to_string\(\)|"
    r"(?:Json|json!|body|message|reason|detail|error_message)\s*[({]"
    r"[\s\S]{0,160}?\b(?:err|e|error)\.to_string\(\)|"
    r'format!\s*\("[^"]*\{(?:err|e|error)\}[\s\S]{0,120}?'
    r"(?:err|e|error)\.to_string\(\)",
    re.MULTILINE,
)


def findings():
    out = []
    for pattern in SRC_GLOBS:
        for path in sorted(ROOT.glob(pattern)):
            rel = path.relative_to(ROOT).as_posix()
            text = path.read_text(encoding="utf-8", errors="replace")
            lines = text.splitlines()
            for m in ECHO_RE.finditer(text):
                no = text[: m.start()].count("\n") + 1
                line = lines[no - 1].strip() if no <= len(lines) else ""
                digest = hashlib.sha256(f"{rel}|{line}".encode()).hexdigest()[:16]
                out.append((rel, no, digest, line))
    return out


def load_allow():
    if not ALLOW.exists():
        return set()
    return {
        ln.split("#")[0].strip()
        for ln in ALLOW.read_text().splitlines()
        if ln.strip() and not ln.startswith("#")
    }


def main():
    found = findings()
    if "--update" in sys.argv:
        ALLOW.write_text(
            "# sha256(relpath + line-content) of known error-echo findings.\n"
            "# Regenerate: python3 tools/redaction_lint.py --update\n"
            + "".join(f"{d}  # {rel}:{no}\n" for rel, no, d, _ in found),
            encoding="utf-8",
        )
        print(f"wrote {len(found)} baselines -> {ALLOW.relative_to(ROOT)}")
        return 0

    allowed = load_allow()
    new = [f for f in found if f[2] not in allowed]
    stale = allowed - {f[2] for f in found}
    print(f"{len(found)} echo sites, {len(new)} unlisted, {len(stale)} stale baselines")
    for rel, no, _d, line in new:
        print(f"  NEW  {rel}:{no}  {line[:110]}")
    if "--check" in sys.argv and new:
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
