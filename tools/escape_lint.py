#!/usr/bin/env python3
"""Ratchet lint: every interpolation into set_inner_html/insertAdjacentHTML
in the WASM frontend must be escape_html-wrapped (or provably static).

Parses each set_inner_html(&format!(...)) call, splits template from args,
and flags arg expressions that touch dynamic data (as_str, field access,
serde_json::Value) without an escape_html wrapper. Baseline lives in
tools/escape_lint.allow as sha256(file + arg); --check fails on new sites.

Usage:
  python3 tools/escape_lint.py            # report
  python3 tools/escape_lint.py --check    # exit 1 on unlisted findings
  python3 tools/escape_lint.py --update   # regenerate baseline
"""
import hashlib
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
ALLOW = ROOT / "tools" / "escape_lint.allow"
TARGET = ROOT / "crates" / "wwv-web" / "src"
CALL_RE = re.compile(r"(set_inner_html|insert_adjacent_html)\s*\(\s*&?\s*format!\s*\(")
DYNAMIC_RE = re.compile(
    r"as_str|\.get\(|entity\.|item\.|\.label|\.title|\.name|\.summary|"
    r"\.detail|\.url|Value::|format!\(|to_string\(\)|\.id\b"
)
SAFE_RE = re.compile(
    r"escape_html|is_empty|^\s*if\s|static|Literal|^\s*\d|^\s*\"|"
    r"as_f64|as_u64|as_bool|\.len\(\)|count\b"
)


def arg_exprs(block: str):
    """Return arg expressions after the top-level format template string."""
    depth = 0
    for i, c in enumerate(block):
        if c in "([{":
            depth += 1
        elif c in ")]}":
            depth -= 1
        elif c == "," and depth == 0:
            return block[i + 1 :]
    return ""


def split_args(args: str):
    out, depth, cur = [], 0, ""
    for c in args:
        if c in "([{":
            depth += 1
        elif c in ")]}":
            depth -= 1
        if c == "," and depth == 0:
            out.append(cur)
            cur = ""
        else:
            cur += c
    out.append(cur)
    return [a.strip() for a in out if a.strip()]


def findings():
    out = []
    for path in sorted(TARGET.glob("**/*.rs")):
        rel = path.relative_to(ROOT).as_posix()
        text = path.read_text(encoding="utf-8", errors="replace")
        for m in CALL_RE.finditer(text):
            i = m.end()
            depth, j = 1, i
            while depth and j < len(text):
                if text[j] == "(":
                    depth += 1
                elif text[j] == ")":
                    depth -= 1
                j += 1
            args = arg_exprs(text[i:j])
            for a in split_args(args):
                if DYNAMIC_RE.search(a) and not SAFE_RE.search(a):
                    no = text[: m.start()].count("\n") + 1
                    digest = hashlib.sha256(f"{rel}|{a}".encode()).hexdigest()[:16]
                    out.append((rel, no, digest, a))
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
            "# sha256(relpath + arg-expr) of known unescaped innerHTML args.\n"
            "# Regenerate: python3 tools/escape_lint.py --update\n"
            + "".join(f"{d}  # {rel}:{no}\n" for rel, no, d, _ in found),
            encoding="utf-8",
        )
        print(f"wrote {len(found)} baselines -> {ALLOW.relative_to(ROOT)}")
        return 0

    allowed = load_allow()
    new = [f for f in found if f[2] not in allowed]
    print(f"{len(found)} unescaped dynamic args, {len(new)} unlisted")
    for rel, no, _d, a in new:
        print(f"  NEW  {rel}:{no}  {a[:100]}")
    if "--check" in sys.argv and new:
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
