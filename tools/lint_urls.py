#!/usr/bin/env python3
"""Rust-port of upstream `scripts/lint-urls.mjs`.

URL linter: flags hardcoded production domain references that should be
env-overridable.

Flags any source line containing a production domain (default
`worldwideview.dev`) UNLESS the line (or the previous line, for multi-line
builder chains like `env::var("X").unwrap_or_else(|_| "...")`) also contains:

  - an env-var read (`env::var`, `process.env`, `std::env`)
  - a fallback operator (`||`, `??`, `unwrap_or`, `or_else`)
  - an explicit suppression comment (`// lint-url: allow`)
  - or is itself a comment line

Usage: python tools/lint_urls.py [--domain <domain>]
Exit: 0 = pass, 1 = violations found
"""

import os
import re
import sys

args = sys.argv[1:]
domain_idx = args.index("--domain") if "--domain" in args else -1
DOMAINS = [args[domain_idx + 1]] if domain_idx >= 0 and domain_idx + 1 < len(args) else ["worldwideview.dev"]

ROOT = os.path.realpath(os.environ.get("LINT_URLS_ROOT", os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
SRC_ROOTS = [d for d in ("crates", "web") if os.path.isdir(os.path.join(ROOT, d))]
EXTS = (".rs", ".js", ".jsx", ".mjs")
EXCLUDE = re.compile(r"node_modules|target/|dist/|build/|coverage|vendor/|\.wasm")
FILE_ALLOW = re.compile(r"\.env|lint_urls|README|\.md$|Cargo\.lock|package-lock|yarn\.lock|pnpm-lock|\.d\.ts$")
LINE_ALLOW = re.compile(
    r"env::var|process\.env|std::env|dotenv|\|\||\?\?|unwrap_or|or_else"
    r"|//\s*lint-url:\s*allow|^\s*//|^\s*\*|^\s*<!--",
    re.I,
)
CFG_TEST = re.compile(r"#\[cfg\(test\)\]")


def test_regions(text: str):
    """Return (start, end) spans of `#[cfg(test)]` modules to skip in .rs files."""
    spans = []
    for m in CFG_TEST.finditer(text):
        brace = text.find("{", m.end())
        if brace == -1:
            continue
        depth = 0
        i = brace
        while i < len(text):
            if text[i] == "{":
                depth += 1
            elif text[i] == "}":
                depth -= 1
                if depth == 0:
                    spans.append((m.start(), i + 1))
                    break
            i += 1
    return spans


def line_offset_spans(text: str, spans):
    """Convert char spans into a set of 1-based line numbers."""
    lines = set()
    for start, end in spans:
        first = text.count("\n", 0, start) + 1
        last = text.count("\n", 0, end) + 1
        lines.update(range(first, last + 1))
    return lines


def walk(directory, out=None):
    out = [] if out is None else out
    for entry in sorted(os.listdir(directory)):
        full = os.path.join(directory, entry)
        if EXCLUDE.search(full):
            continue
        if os.path.isdir(full):
            walk(full, out)
        elif full.endswith(EXTS) and not FILE_ALLOW.search(full):
            out.append(full)
    return out


def main() -> int:
    found = []
    for src_root in SRC_ROOTS:
        for full in walk(os.path.join(ROOT, src_root)):
            with open(full, encoding="utf-8", errors="replace") as fh:
                lines = fh.read().split("\n")
            text = "\n".join(lines)
            skip_lines = (
                line_offset_spans(text, test_regions(text)) if full.endswith(".rs") else set()
            )
            rel = os.path.relpath(full, ROOT).replace(os.sep, "/")
            for i, line in enumerate(lines):
                lineno = i + 1
                if lineno in skip_lines:
                    continue
                if not any(d in line for d in DOMAINS):
                    continue
                if LINE_ALLOW.search(line):
                    continue
                prev = lines[i - 1] if i > 0 else ""
                if re.search(r"env::var|process\.env|std::env", prev):
                    continue
                found.append(f"  {rel}:{lineno}: {line.strip()}")
    if not found:
        print("lint-urls: no hardcoded production domains found")
        return 0
    print("lint-urls: hardcoded production domain references found:", file=sys.stderr)
    for f in found:
        print(f, file=sys.stderr)
    print(
        "\nMake the value env-overridable, or annotate the line with `// lint-url: allow` if a hardcode is intentional.",
        file=sys.stderr,
    )
    return 1


if __name__ == "__main__":
    sys.exit(main())
