#!/usr/bin/env python3
"""Rust-port of upstream `scripts/check-demo-gates.mjs`.

Static CI guardrail: every mutating API route (POST/PUT/PATCH/DELETE) must
carry demo/edition-aware protection, or the check fails.

Why this exists
---------------
The demo edition is public-by-default, so each mutating API route must
self-guard. If a developer adds a new mutating route without thinking about
demo access, CI fails and the author is forced to add a gate (or document an
intentional opt-out). This is a pragmatic static scan, not a perfect analysis:
it looks for the presence of known gate primitives in the handler body, it
does not prove they are wired to the right check.

Accepted gate evidence (any ONE is sufficient, in the handler body or a
same-file helper it delegates to):
  - `// demo-gate: allow` inline opt-out comment
  - `state.demo_mode` / `is_demo_admin_session` (edition checks)
  - `authenticate_*` / `require_session` / `admin_session` / `require_marketplace_user` (session auth)
  - `cross_service` (HMAC cross-service auth)
  - `setup_token` / `configured_admin_password` / `create_initial_admin_user` (setup credentials)
  - `plugin_install_enabled` / `verify_api_key` / `verify_bearer` / `verify_marketplace_token` (token/feature auth)
  - dev-env gates: `debug_assertions`, `NODE_ENV`, `WWV_PLUGIN_DEV`, `WWV_ENABLE_SIDELOAD`

Rate limiting alone is NOT sufficient — `route_layer(...enforce_rate_limit...)`
throttles abuse; it does not authorise the caller, and does not count.

Upstream scans `route.ts` files; here the scan extracts handler identifiers
from `post/put/patch/delete(...)` calls inside `.route(...)` registrations in
`crates/wwv-server/src/`, locates each handler function body, and requires
evidence in that body or signature.

Usage:
  python tools/check_demo_gates.py          # run from repo root
Exit code 0 when no violations, 1 otherwise.
"""

import os
import re
import sys

ROOT = os.path.realpath(os.environ.get("DEMO_GATES_ROOT", os.path.dirname(os.path.dirname(os.path.abspath(__file__)))))
SRC_DIR = os.path.join(ROOT, "crates", "wwv-server", "src")

# Files excluded from the scan entirely. The Better Auth surface is the auth
# stack itself — sign-in/sign-up/session endpoints cannot require a session
# and are governed by their own parity tests.
SKIP_FILES = {
    "crates/wwv-server/src/auth_routes.rs",
}

# Allowlist for known-safe mutating routes that do not need a demo gate.
# Prefer adding a `// demo-gate: allow` comment in the handler instead — the
# comment travels with the handler and forces a fresh decision when the
# handler is edited. Entries are `relative/file.rs::handler -> reason`.
ALLOWLIST = {}

EVIDENCE_PATTERNS = [
    ("demo_mode", re.compile(r"\bdemo_mode\b")),
    ("is_demo_admin_session", re.compile(r"\bis_demo_admin_session\b")),
    ("authenticate_*", re.compile(r"\bauthenticate_[a-z_]+\b")),
    ("require_*", re.compile(r"\brequire_[a-z_]+\b")),
    ("plugin_install_enabled", re.compile(r"\bplugin_install_enabled\b")),
    ("admin_session", re.compile(r"\badmin_session\b")),
    ("cross_service", re.compile(r"cross_service")),
    ("verify_api_key", re.compile(r"\bverify_api_key\b")),
    ("verify_bearer", re.compile(r"\bverify_bearer\b")),
    ("verify_marketplace_token", re.compile(r"\bverify_marketplace_token\b")),
    ("setup_token", re.compile(r"setup_token", re.I)),
    ("create_initial_admin_user", re.compile(r"\bcreate_initial_admin_user\b")),
    ("configured_admin_password", re.compile(r"\bconfigured_admin_password\b")),
    ("dev-env gate", re.compile(r"\bdebug_assertions\b|\bNODE_ENV\b|\bWWV_PLUGIN_DEV\b|\bWWV_ENABLE_SIDELOAD\b")),
]

OPT_OUT_COMMENT = re.compile(r"//\s*demo-gate:\s*allow\b")
CALL_IDENT = re.compile(r"\b([A-Za-z_][A-Za-z0-9_]*)\s*\(")
MAX_DEPTH = 3

MUTATING = ("post", "put", "patch", "delete")
METHOD_CALL = re.compile(r"\b(post|put|patch|delete|options|head)\s*\(")
ROUTE_CALL = re.compile(r"\.route\s*\(")
FN_DEF = re.compile(r"(?:pub(?:\(crate\))?\s+)?(?:async\s+)?fn\s+([A-Za-z_][A-Za-z0-9_]*)\s*[(<]")
IDENT = re.compile(r"^[A-Za-z_][A-Za-z0-9_:]*$")


def match_paren(text: str, open_idx: int) -> int:
    """Return index just past the paren matching text[open_idx]."""
    depth = 0
    i = open_idx
    n = len(text)
    in_str = False
    while i < n:
        c = text[i]
        if in_str:
            if c == "\\":
                i += 2
                continue
            if c == '"':
                in_str = False
        else:
            if c == '"':
                in_str = True
            elif c == "(":
                depth += 1
            elif c == ")":
                depth -= 1
                if depth == 0:
                    return i + 1
        i += 1
    return n


def match_brace(text: str, open_idx: int) -> int:
    """Return index just past the brace matching text[open_idx].

    Good enough for handler bodies: skips strings and line comments.
    """
    depth = 0
    i = open_idx
    n = len(text)
    in_str = False
    in_char = False
    in_line = False
    in_block = 0
    while i < n:
        c = text[i]
        nxt = text[i + 1] if i + 1 < n else ""
        if in_line:
            if c == "\n":
                in_line = False
        elif in_block:
            if c == "/" and nxt == "*":
                in_block += 1
                i += 1
            elif c == "*" and nxt == "/":
                in_block -= 1
                i += 1
        elif in_str:
            if c == "\\":
                i += 2
                continue
            if c == '"':
                in_str = False
        elif in_char:
            if c == "\\":
                i += 2
                continue
            if c == "'":
                in_char = False
        else:
            if c == "/" and nxt == "/":
                in_line = True
                i += 1
            elif c == "/" and nxt == "*":
                in_block = 1
                i += 1
            elif c == '"':
                in_str = True
            elif c == "'":
                in_char = True
            elif c == "{":
                depth += 1
            elif c == "}":
                depth -= 1
                if depth == 0:
                    return i + 1
        i += 1
    return n


def handler_args(arg_text: str):
    """Yield (method, ident) for mutating method calls inside a route arg."""
    for m in METHOD_CALL.finditer(arg_text):
        method = m.group(1)
        if method not in MUTATING:
            continue
        open_idx = arg_text.index("(", m.start())
        close = match_paren(arg_text, open_idx)
        inner = arg_text[open_idx + 1 : close - 1].strip()
        inner = inner.split(",")[0].strip()
        if IDENT.match(inner):
            yield method, inner.split("::")[-1]


def find_fn_bodies(sources):
    """Map fn name -> (file, body_text) across all sources."""
    bodies = {}
    for rel, text in sources.items():
        for m in FN_DEF.finditer(text):
            name = m.group(1)
            brace = text.find("{", m.end())
            if brace == -1:
                continue
            end = match_brace(text, brace)
            sig_and_body = text[m.start() : end]
            bodies.setdefault(name, (rel, sig_and_body))
    return bodies


def _evidence_in(text: str) -> bool:
    return OPT_OUT_COMMENT.search(text) is not None or any(
        p.search(text) for _, p in EVIDENCE_PATTERNS
    )


def has_gate(text: str, rel: str, handler: str, fn_bodies, visited=None) -> bool:
    if f"{rel}::{handler}" in ALLOWLIST:
        return True
    if _evidence_in(text):
        return True
    # Follow same-file helper calls (e.g. `enable` -> `set_enabled` ->
    # `require_marketplace_user`), bounded so delegation chains terminate.
    # Same-file only: following into shared cross-file helpers would let a
    # stray `demo_mode` in a common util satisfy every handler transitively.
    visited = visited or set()
    if handler in visited or len(visited) >= MAX_DEPTH:
        return False
    visited.add(handler)
    for callee in CALL_IDENT.findall(text):
        found = fn_bodies.get(callee)
        if found is None:
            continue
        callee_rel, callee_body = found
        if callee_rel != rel:
            continue
        if has_gate(callee_body, callee_rel, callee, fn_bodies, visited):
            return True
    return False


def main() -> int:
    if not os.path.isdir(SRC_DIR):
        print(f"check-demo-gates: {SRC_DIR} not found — run from the repo root", file=sys.stderr)
        return 1

    sources = {}
    for entry in sorted(os.listdir(SRC_DIR)):
        if entry.endswith(".rs"):
            rel = f"crates/wwv-server/src/{entry}"
            with open(os.path.join(SRC_DIR, entry), encoding="utf-8", errors="replace") as fh:
                sources[rel] = fh.read()

    fn_bodies = find_fn_bodies(sources)

    results = []  # (rel, handler, ok)
    for rel, text in sources.items():
        if rel in SKIP_FILES:
            continue
        for m in ROUTE_CALL.finditer(text):
            open_idx = text.index("(", m.start())
            close = match_paren(text, open_idx)
            arg_text = text[open_idx + 1 : close - 1]
            for method, handler in handler_args(arg_text):
                found = fn_bodies.get(handler)
                if found is None:
                    results.append((rel, handler, False, "handler body not found"))
                    continue
                body_rel, body = found
                results.append((rel, handler, has_gate(body, body_rel, handler, fn_bodies), ""))

    failed = [r for r in results if not r[2]]
    for rel, handler, _, note in failed:
        extra = f" ({note})" if note else ""
        print(f"FAIL {rel}::{handler} (mutating route handler has no demo gate){extra}", file=sys.stderr)

    print(f"Demo-gate check: {len(results) - len(failed)} passed, {len(failed)} failed")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
