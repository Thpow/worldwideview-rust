#!/usr/bin/env python3
"""Materialize repo-ready data-source packages as standalone private git repos.

GitHub repository creation is intentionally not embedded here: organization/user
repo creation is approval- and permission-gated. This script performs every local
step deterministically and emits a machine-readable index suitable for a later
bulk GitHub provisioning step.
"""
import argparse
import json
import shutil
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def package_dirs(profile):
    base = ROOT / "data-sources" / profile
    if not base.exists():
        return []
    return sorted(path for path in base.iterdir() if path.is_dir() and (path / "plugin.json").is_file())


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--output", type=Path, default=ROOT.parent / "worldwideview-source-repos")
    parser.add_argument("--profiles", default="core,generated")
    parser.add_argument("--limit", type=int, default=0, help="0 means no limit")
    parser.add_argument("--prefix", default="wwv-source-")
    args = parser.parse_args()

    args.output.mkdir(parents=True, exist_ok=True)
    repos = []
    for profile in [part.strip() for part in args.profiles.split(",") if part.strip()]:
        for package in package_dirs(profile):
            manifest = json.loads((package / "plugin.json").read_text())
            repo_name = args.prefix + package.name
            destination = args.output / repo_name
            if destination.exists():
                shutil.rmtree(destination)
            shutil.copytree(package, destination)
            subprocess.run(["git", "init", "-q", "-b", "main"], cwd=destination, check=True)
            subprocess.run(["git", "add", "plugin.json", "README.md"], cwd=destination, check=True)
            commit = subprocess.run(
                ["git", "commit", "-q", "-m", "feat: initial WorldWideView data-source package"],
                cwd=destination,
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
            )
            repos.append({
                "repoName": repo_name,
                "path": str(destination),
                "profile": profile,
                "pluginId": manifest["id"],
                "name": manifest["name"],
                "visibility": "private",
                "committed": commit.returncode == 0,
            })
            if args.limit and len(repos) >= args.limit:
                break
        if args.limit and len(repos) >= args.limit:
            break

    index = {
        "schema": "wwv-source-repo-index/v1",
        "count": len(repos),
        "visibility": "private",
        "repos": repos,
    }
    (args.output / "index.json").write_text(json.dumps(index, indent=2, sort_keys=True) + "\n")
    print(f"materialized {len(repos)} local private-ready repositories under {args.output}")


if __name__ == "__main__":
    main()
