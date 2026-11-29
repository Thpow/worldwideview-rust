#!/usr/bin/env python3
"""Rust-port of upstream `scripts/check-doc-references.mjs`.

A published file must not point at something this repository does not publish.
Scans tracked files for references to non-existent paths:

  - references to internal maintainer material (.planning/, .agents/context/,
    .agents/research/, .agents/plans/) fail, since that material is not shipped
  - other .agents/ paths and relative markdown links fail when the target does
    not exist in this repository

Lines that explicitly say the material is not shipped are disclaimers, not dead
links, and pass. So do naming conventions, template/example pairs, and paths a
reader is expected to create (local-plugins/, local-seeders/, target/, ...).

Usage: python tools/check_doc_references.py [file ...]
"""

import os
import re
import subprocess
import sys

ROOT = os.path.realpath(os.environ.get("DOC_REFERENCES_ROOT", os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
SELF = "tools/check_doc_references.py"

SCANNED = re.compile(r"\.(md|mdc|mjs|cjs|js|jsx|ts|tsx|rs|json|ya?ml|ps1|sh|txt|example)$", re.I)
MARKDOWN = re.compile(r"\.mdc?$", re.I)
INTERNAL = (".planning", ".agents/context", ".agents/research", ".agents/plans")
AGENT_PATH = re.compile(r"\.agents/[A-Za-z0-9._/-]*[A-Za-z0-9_-]")
MD_LINK = re.compile(r"\]\(([^)\s]+)\)")
EXTERNAL = re.compile(r"^(https?:|mailto:|#)")
PLACEHOLDER = re.compile(r"[<>{}*]|YYYY|XXX|\.\.\.")
MARKED_INTERNAL = re.compile(
    r"not shipped|not published|internal (maintainer|only|skill|documentation|note|command)"
    r"|maintainers? only|private (workspace )?repo|not in this (public )?repo"
    r"|is not part of this repo|not part of this repo",
    re.I,
)
NOT_PUBLISHED_ON_PURPOSE = (
    "local-plugins",
    "local-seeders",
    "node_modules",
    ".next",
    "target",
    ".agents/worktrees",
)


def is_internal(target: str) -> bool:
    return any(target == p or target.startswith(p + "/") for p in INTERNAL)


def on_purpose(target: str) -> bool:
    return any(target == p or target.startswith(p + "/") for p in NOT_PUBLISHED_ON_PURPOSE)


def main() -> int:
    tracked = (
        subprocess.run(["git", "ls-files"], cwd=ROOT, capture_output=True, text=True, check=True)
        .stdout.splitlines()
    )
    tracked = [f for f in tracked if f]
    published = set(tracked)

    def publishes(target: str) -> bool:
        clean = re.sub(r"^\./", "", target)
        clean = re.sub(r"[#?].*$", "", clean).rstrip("/")
        if clean == "":
            return True
        if clean in published:
            return True
        return any(f.startswith(clean + "/") for f in tracked)

    argv = sys.argv[1:]
    candidates = argv if argv else [f for f in tracked if SCANNED.search(f) and f != SELF]

    # A symlink is one file with two names; check it once.
    files = []
    seen = set()
    for file in candidates:
        full = file if os.path.isabs(file) else os.path.join(ROOT, file)
        if not os.path.isfile(full):
            continue
        real = os.path.realpath(full)
        if real in seen:
            continue
        seen.add(real)
        files.append(file)

    problems = set()
    references = 0

    for file in files:
        full = file if os.path.isabs(file) else os.path.join(ROOT, file)
        with open(full, encoding="utf-8", errors="replace") as fh:
            lines = fh.read().split("\n")
        file_dir = os.path.dirname(file).replace(os.sep, "/")
        for index, line in enumerate(lines):
            if MARKED_INTERNAL.search(line):
                continue
            where = f"{file}:{index + 1}"
            for target in AGENT_PATH.findall(line):
                references += 1
                if PLACEHOLDER.search(target) or on_purpose(target):
                    continue
                # A template pointing at the file it is a template for is correct.
                if file == target + ".example" or target == re.sub(r"\.example$", "", file):
                    continue
                if is_internal(target):
                    problems.add(f"{where}  ->  {target}  (internal maintainer material, not published here)")
                elif not publishes(target):
                    problems.add(f"{where}  ->  {target}  (this repository does not have that file)")
            if not MARKDOWN.search(file):
                continue
            for raw in MD_LINK.findall(line):
                if EXTERNAL.match(raw) or PLACEHOLDER.search(raw):
                    continue
                references += 1
                target = re.sub(r"[#?].*$", "", raw)
                if target.startswith("/"):
                    resolved = target[1:]
                else:
                    resolved = os.path.normpath(os.path.join(file_dir, target)).replace(os.sep, "/")
                if on_purpose(resolved):
                    continue
                if file == resolved + ".example" or resolved == re.sub(r"\.example$", "", file):
                    continue
                if not publishes(resolved):
                    problems.add(f"{where}  ->  {raw}  (this repository does not have that path)")

    problems = sorted(problems)
    if not problems:
        print(f"doc references: {len(files)} files, {references} references checked, all resolve")
        return 0
    print(f"doc references: {len(problems)} dead reference(s) across {len(files)} files", file=sys.stderr)
    for problem in problems:
        print(f"  - {problem}", file=sys.stderr)
    return 1


if __name__ == "__main__":
    sys.exit(main())
