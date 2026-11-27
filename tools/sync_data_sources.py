#!/usr/bin/env python3
"""Refresh first-party and generated WorldWideView data-source packages."""
import argparse
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--target", type=int, default=32000)
    parser.add_argument("--skip-generated", action="store_true")
    parser.add_argument("--pages-per-term", type=int, default=2)
    parser.add_argument("--socrata-target", type=int, default=1500)
    parser.add_argument("--skip-socrata", action="store_true")
    parser.add_argument("--opendatasoft-target", type=int, default=3200)
    parser.add_argument("--ckan-arcgis-target", type=int, default=300)
    parser.add_argument("--ckan-open-target", type=int, default=1800)
    parser.add_argument("--europa-target", type=int, default=1000)
    parser.add_argument("--skip-opendatasoft", action="store_true")
    parser.add_argument("--skip-ckan-arcgis", action="store_true")
    parser.add_argument("--skip-ckan-open", action="store_true")
    parser.add_argument("--skip-europa", action="store_true")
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
    if not args.skip_opendatasoft:
        commands.append([
            sys.executable,
            str(ROOT / "tools" / "harvest_opendatasoft_sources.py"),
            "--target",
            str(args.opendatasoft_target),
        ])
    if not args.skip_ckan_arcgis:
        commands.append([
            sys.executable,
            str(ROOT / "tools" / "harvest_ckan_arcgis_sources.py"),
            "--target",
            str(args.ckan_arcgis_target),
        ])
    if not args.skip_ckan_open:
        commands.append([
            sys.executable,
            str(ROOT / "tools" / "harvest_ckan_open_sources.py"),
            "--target",
            str(args.ckan_open_target),
        ])
    if not args.skip_europa:
        commands.append([
            sys.executable,
            str(ROOT / "tools" / "harvest_europa_sources.py"),
            "--target",
            str(args.europa_target),
        ])
    commands.append([
        sys.executable,
        str(ROOT / "tools" / "enrich_source_presentation.py"),
        str(ROOT / "data-sources"),
    ])
    for command in commands:
        print("+", " ".join(command), flush=True)
        subprocess.run(command, cwd=ROOT, check=True)
    print("data-source catalog synchronized")


if __name__ == "__main__":
    main()
