#!/usr/bin/env python3
"""Refresh first-party and generated WorldWideView data-source packages."""
import argparse
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--target", type=int, default=1000)
    parser.add_argument("--skip-generated", action="store_true")
    parser.add_argument("--pages-per-term", type=int, default=2)
    parser.add_argument("--socrata-target", type=int, default=500)
    parser.add_argument("--skip-socrata", action="store_true")
    args = parser.parse_args()

    commands = [
        [sys.executable, str(ROOT / "tools" / "generate_core_sources.py")],
        [sys.executable, str(ROOT / "tools" / "generate_usgs_water_sources.py")],
    ]
    if not args.skip_generated:
        commands.append([
            sys.executable,
            str(ROOT / "tools" / "harvest_arcgis_sources.py"),
            "--target",
            str(args.target),
            "--pages-per-term",
            str(args.pages_per_term),
        ])
    if not args.skip_socrata:
        commands.append([
            sys.executable,
            str(ROOT / "tools" / "harvest_socrata_sources.py"),
            "--target",
            str(args.socrata_target),
        ])
    for command in commands:
        print("+", " ".join(command), flush=True)
        subprocess.run(command, cwd=ROOT, check=True)
    print("data-source catalog synchronized")


if __name__ == "__main__":
    main()
