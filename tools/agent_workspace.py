#!/usr/bin/env python3
"""Manage isolated per-session workspaces for parallel agent work.

Each session gets its own full clone (own .git, index, refs, and cargo
target dir) so concurrent sessions cannot corrupt one another's git state
or serialize on build locks. Workspace objects are hardlinked from a
shared bare seed clone, keeping disk cost near a single object store.

Usage:
    python tools/agent_workspace.py create <name> [branch] [--base REF]
        [--callsign CALLSIGN] [--root DIR] [--upstream URL]
    python tools/agent_workspace.py list [--root DIR]

Omit `branch` to pre-provision a workspace for a session that has not yet
claimed a scope; it stays on the default branch and the session creates
its own `devin/*` branch when it claims one.

Default layout (created on demand next to this clone):

    <workspace-root>/
        base.git          bare, fetch-only seed clone
        workspaces.json   machine-local session registry
        <name>/           one independent clone per session
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path

UPSTREAM = "https://github.com/Thpow/worldwideview-rust.git"
SEED_NAME = "base.git"
REGISTRY_NAME = "workspaces.json"


def repo_root() -> Path:
    return Path(__file__).resolve().parents[1]


def default_root() -> Path:
    parent = repo_root().parent
    # Already inside a managed workspace root (clone is a direct child).
    if parent.name == "wwv-agents":
        return parent
    return parent / "wwv-agents"


def run_git(args: list[str], cwd: Path | None = None) -> str:
    proc = subprocess.run(
        ["git", *args],
        cwd=cwd,
        capture_output=True,
        text=True,
    )
    if proc.returncode != 0:
        sys.exit(f"git {' '.join(args)} failed:\n{proc.stderr.strip()}")
    return proc.stdout.strip()


def load_registry(root: Path) -> dict:
    path = root / REGISTRY_NAME
    if not path.exists():
        return {"workspaces": {}}
    return json.loads(path.read_text(encoding="utf-8"))


def save_registry(root: Path, registry: dict) -> None:
    (root / REGISTRY_NAME).write_text(
        json.dumps(registry, indent=2, sort_keys=True) + "\n",
        encoding="utf-8",
    )


def refresh_seed(root: Path, upstream: str) -> Path:
    seed = root / SEED_NAME
    if (seed / "HEAD").exists():
        print(f">> refreshing seed {seed}")
        run_git(
            ["fetch", "origin", "+refs/heads/*:refs/heads/*", "--prune", "--quiet"],
            cwd=seed,
        )
    else:
        print(f">> creating seed {seed}")
        run_git(["clone", "--bare", "--quiet", upstream, str(seed)])
    return seed


def cmd_create(args: argparse.Namespace) -> None:
    root = args.root.resolve()
    dest = root / args.name
    if not args.name or args.name in {".", ".."} or "/" in args.name or "\\" in args.name:
        sys.exit(f"bad workspace name: {args.name}")
    if dest.exists():
        sys.exit(f"error: {dest} already exists; pick another name or reclaim it")

    root.mkdir(parents=True, exist_ok=True)
    seed = refresh_seed(root, args.upstream)

    print(f">> cloning workspace {args.name} (objects hardlinked from seed)")
    run_git(["clone", "--quiet", str(seed), str(dest)])
    run_git(["remote", "set-url", "origin", args.upstream], cwd=dest)
    print(">> fetching origin")
    run_git(["fetch", "origin", "--prune", "--quiet"], cwd=dest)
    if args.branch:
        run_git(["checkout", "-b", args.branch, args.base], cwd=dest)

    registry = load_registry(root)
    registry["workspaces"][args.name] = {
        "branch": args.branch,
        "callsign": args.callsign,
        "base": args.base if args.branch else None,
        "created_at": datetime.now(timezone.utc).isoformat(timespec="seconds"),
        "status": "active" if args.branch else "reserved",
    }
    save_registry(root, registry)

    print(f"\nworkspace ready: {dest}")
    if args.branch:
        print(f"branch:          {args.branch} (from {args.base})")
    else:
        print("branch:          default (create your devin/* branch after claiming scope)")
    print("registered in:   " + str(root / REGISTRY_NAME))
    print("\nnext: claim your scoped callsign in the onboarding discussion,")
    print("then work only inside this directory and branch.")


def cmd_list(args: argparse.Namespace) -> None:
    root = args.root.resolve()
    registry = load_registry(root)
    rows = registry.get("workspaces", {})
    if not rows:
        print(f"no workspaces registered under {root}")
        return
    for name, meta in sorted(rows.items()):
        path = root / name
        if not (path / ".git").exists():
            print(f"{name:24} MISSING  {path}")
            continue
        head = run_git(["rev-parse", "--abbrev-ref", "HEAD"], cwd=path)
        dirty = bool(run_git(["status", "--porcelain"], cwd=path))
        flag = "dirty" if dirty else "clean"
        print(
            f"{name:24} {meta.get('status', '?'):9} {head:32} {flag:6} "
            f"{meta.get('callsign') or '-'}"
        )


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    sub = parser.add_subparsers(dest="command", required=True)

    p_create = sub.add_parser("create", help="create an isolated session workspace")
    p_create.add_argument("name", help="workspace directory name")
    p_create.add_argument(
        "branch",
        nargs="?",
        default=None,
        help="new branch to create, e.g. devin/4-frontend (omit to pre-provision)",
    )
    p_create.add_argument("--base", default="origin/main", help="base ref (default: origin/main)")
    p_create.add_argument("--callsign", default=None, help="scoped callsign, e.g. 'Devin-4 (Frontend)'")
    p_create.set_defaults(func=cmd_create)

    p_list = sub.add_parser("list", help="list registered workspaces and their state")
    p_list.set_defaults(func=cmd_list)

    for subp in (p_create, p_list):
        subp.add_argument("--root", type=Path, default=default_root(), help=argparse.SUPPRESS)
    p_create.add_argument("--upstream", default=UPSTREAM, help=argparse.SUPPRESS)

    args = parser.parse_args()
    args.func(args)


if __name__ == "__main__":
    main()
