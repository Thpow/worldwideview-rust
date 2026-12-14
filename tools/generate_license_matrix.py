#!/usr/bin/env python3
"""Generate sources-license-matrix.csv from source package manifests.

The matrix is intentionally conservative: public endpoints are not marked
redistributable unless the source metadata carries an affirmative open license.
The first 200 rows are the highest-frequency core sources (the active polling
profile), ordered by poll interval then package id for deterministic review.
"""
from __future__ import annotations

import csv
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "sources-license-matrix.csv"
CORE = ROOT / "data-sources" / "core"


def classify(license_text: str, homepage: str) -> tuple[str, str, str]:
    text = license_text.lower()
    attribution = ""
    notes = "reviewed license family; verify upstream terms before redistribution"

    if "cc by 4.0" in text or "creative commons attribution" in text:
        attribution = "Source attribution required under CC BY 4.0"
        if "edge or not" in text:
            attribution = "Edge or Not, CC BY 4.0"
        note = "Creative Commons Attribution family"
        if "open government licence" in text:
            attribution += "; UKMTO incident text under Open Government Licence v3.0"
            note += " plus UK Open Government Licence"
        return "y", attribution, note
    if "open government licence" in text:
        return "y", "Contains public sector information licensed under the Open Government Licence v3.0", "UK Open Government Licence family"
    if "us government public data" in text or "noaa public data" in text:
        return "y", "NOAA/U.S. Government source attribution requested", "US federal public data generally not subject to domestic copyright"
    if text in {"cc0", "public domain"} or "public domain" in text:
        return "y", "Source attribution requested", "Public-domain/CC0 family"

    market_markers = (
        "exchange/market data",
        "market-data api",
        "market data",
        "kalshi public market-data",
        "yahoo finance",
        "nasdaq trader",
        "ercot public dashboard data",
        "caiso public outlook data",
        "caiso public oasis data",
        "iso new england public operations data",
    )
    if any(marker in text for marker in market_markers):
        return "n", attribution, "market/exchange content rights reserved or contractually restricted; use internally unless separate permission is obtained"

    if "strait of hormuz ship monitor" in text:
        return "unknown", attribution, "free endpoint but no explicit redistribution license found in package metadata"
    if text in {"public/open data", "open data", "public data", ""}:
        return "unknown", attribution, "metadata says public/open but does not identify an affirmative redistribution license"
    return "unknown", attribution, "unrecognized license family; manual review required"


def provider_attribution(manifest: dict, source: dict, homepage: str) -> str:
    license_text = str(source.get("license") or "").lower()
    for marker, provider in (
        ("kalshi", "Kalshi"),
        ("yahoo finance", "Yahoo Finance"),
        ("nasdaq", "Nasdaq Trader"),
        ("miso", "MISO"),
        ("iso new england", "ISO New England"),
        ("ieso", "IESO"),
        ("aemo", "AEMO"),
        ("ercot", "ERCOT"),
        ("elexon", "Elexon"),
        ("caiso", "CAISO"),
    ):
        if marker in license_text:
            return provider
    for key in ("attribution", "provider", "owner"):
        value = source.get(key) or manifest.get(key)
        if isinstance(value, str) and value.strip():
            return value.strip()
    name = str(manifest.get("name") or manifest.get("id") or "source")
    for marker in (" from ", " by ", " via "):
        if marker in name:
            tail = name.split(marker, 1)[1].strip()
            if tail and len(tail) <= 80:
                return tail
    if homepage:
        host = homepage.split("/", 3)[2] if "://" in homepage and len(homepage.split("/", 3)) > 2 else homepage
        return host.removeprefix("www.")
    return "Upstream source"


def rows() -> list[dict[str, str]]:
    packages = []
    for path in sorted(CORE.glob("*/plugin.json")):
        try:
            manifest = json.loads(path.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError):
            continue
        source = manifest.get("x-wwv-source") or {}
        datasource = manifest.get("dataSource") or {}
        license_text = str(source.get("license") or manifest.get("license") or "").strip()
        homepage = str(source.get("homepage") or source.get("resourceUrl") or datasource.get("url") or "").strip()
        redistributable, family_attribution, notes = classify(license_text, homepage)
        attribution = family_attribution or provider_attribution(manifest, source, homepage)
        interval = int(datasource.get("pollInterval") or 86_400_000)
        packages.append((interval, str(manifest.get("id") or path.parent.name), {
            "id": str(manifest.get("id") or path.parent.name),
            "license": license_text or "unspecified",
            "redistributable": redistributable,
            "attribution": attribution,
            "notes": notes,
        }))
    return [row for _, _, row in sorted(packages, key=lambda item: (item[0], item[1]))[:200]]


def main() -> int:
    selected = rows()
    with OUT.open("w", encoding="utf-8", newline="") as handle:
        writer = csv.DictWriter(handle, fieldnames=["id", "license", "redistributable", "attribution", "notes"], lineterminator="\n")
        writer.writeheader()
        writer.writerows(selected)
    counts = {key: sum(row["redistributable"] == key for row in selected) for key in ("y", "n", "unknown")}
    print(f"wrote {OUT.relative_to(ROOT)}: {len(selected)} rows ({counts['y']} y, {counts['n']} n, {counts['unknown']} unknown)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
