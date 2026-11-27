#!/usr/bin/env python3
"""Harvest geospatial OpenDataSoft datasets into repo-ready packages."""
import argparse
import concurrent.futures
import hashlib
import json
import re
import urllib.parse
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "data-sources" / "generated-opendatasoft"
USER_AGENT = "WorldWideView-Rust/0.1 (+https://github.com/Thpow/worldwideview-rust)"
DOMAINS = [
    "public.opendatasoft.com",
    "opendata.paris.fr",
    "data.iledefrance.fr",
    "opendata.bordeaux-metropole.fr",
    "data.rennesmetropole.fr",
    "data.strasbourg.eu",
    "data.laregion.fr",
    "data.toulouse-metropole.fr",
    "data.nantesmetropole.fr",
    "data.sncf.com",
    "data.metropole-rouen-normandie.fr",
    "data.economie.gouv.fr",
    "data.iledefrance-mobilites.fr",
    "opendata.vancouver.ca",
    "opendata.brussels.be",
]

COLORS = {
    "aviation": "#60a5fa", "maritime": "#0ea5e9", "conflict": "#ef4444",
    "natural-disaster": "#f97316", "infrastructure": "#facc15", "space": "#a855f7",
    "economic": "#fde047", "intelligence": "#22d3ee",
}


def slugify(value, limit=70):
    slug = re.sub(r"[^a-z0-9]+", "-", value.lower()).strip("-")
    return (slug[:limit].strip("-") or "source")


def fetch_json(url, params=None, timeout=25):
    if params:
        url += "?" + urllib.parse.urlencode(params)
    request = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
    with urllib.request.urlopen(request, timeout=timeout) as response:
        return json.load(response)


def catalog(domain):
    rows = []
    offset = 0
    while True:
        try:
            payload = fetch_json(
                f"https://{domain}/api/v2/catalog/datasets",
                {"limit": 100, "offset": offset},
            )
        except Exception:
            break
        batch = payload.get("datasets", [])
        rows.extend(batch)
        if len(batch) < 100:
            break
        offset += 100
        if offset >= int(payload.get("total_count") or 0):
            break
    return rows


def category_for(title, keywords):
    text = (title + " " + " ".join(keywords)).lower()
    tests = [
        ("natural-disaster", ["fire", "flood", "storm", "earthquake", "risk", "emergency", "avalanche", "incendie", "inondation"]),
        ("maritime", ["water", "river", "port", "marine", "coast", "beach", "eau", "rivière", "fleuve", "port"]),
        ("aviation", ["airport", "aviation", "flight", "aéroport"]),
        ("conflict", ["crime", "police", "accident", "security", "délit", "accident"]),
        ("economic", ["business", "market", "tourism", "economic", "agriculture", "farm", "commerce", "tourisme"]),
        ("infrastructure", ["road", "traffic", "transport", "station", "bridge", "energy", "charging", "utility", "cycle", "bike", "tram", "metro", "bus", "voie", "transport", "énergie"]),
    ]
    for category, words in tests:
        if any(word in text for word in words):
            return category
    return "intelligence"


def label_field(fields, geo_name):
    preferred = ["name", "nom", "title", "libelle", "label", "adresse", "address", "station", "site"]
    names = [field.get("name") for field in fields if field.get("type") in ("text", "string")]
    for wanted in preferred:
        for name in names:
            if name and wanted in name.lower() and name != geo_name:
                return name
    return names[0] if names else None


def candidates_for_domain(domain):
    output = []
    for wrapper in catalog(domain):
        dataset = wrapper.get("dataset", {})
        fields = dataset.get("fields", [])
        geo = next((field for field in fields if field.get("type") == "geo_point_2d"), None)
        if not geo or not dataset.get("has_records", True):
            continue
        dataset_id = dataset.get("dataset_id")
        if not dataset_id or "@" in dataset_id:
            continue
        metas = dataset.get("metas", {}).get("default", {})
        title = metas.get("title") or dataset_id.replace("-", " ")
        keywords = metas.get("keyword") or []
        if isinstance(keywords, str):
            keywords = [keywords]
        modified = metas.get("modified") or metas.get("metadata_processed") or ""
        output.append({
            "domain": domain,
            "id": dataset_id,
            "title": title,
            "description": re.sub(r"<[^>]+>", " ", metas.get("description") or "OpenDataSoft geospatial dataset."),
            "theme": metas.get("theme") or [],
            "keywords": keywords,
            "modified": modified,
            "geoField": geo["name"],
            "labelField": label_field(fields, geo["name"]),
            "propertyFields": [
                field.get("name")
                for field in fields
                if field.get("name")
                and field.get("name") != geo["name"]
                and field.get("type") in ("text", "int", "double", "date", "datetime")
            ][:8],
            "category": category_for(title, keywords),
        })
    return output


def validate(candidate):
    url = f"https://{candidate['domain']}/api/v2/catalog/datasets/{candidate['id']}/exports/json"
    try:
        rows = fetch_json(url, {"limit": 1}, timeout=20)
    except Exception:
        return None
    if not isinstance(rows, list) or not rows:
        return None
    geo = rows[0].get(candidate["geoField"])
    try:
        lat = float(geo.get("lat"))
        lon = float(geo.get("lon"))
    except Exception:
        return None
    if not (-90 <= lat <= 90 and -180 <= lon <= 180):
        return None
    return candidate


def manifest_for(candidate):
    digest = hashlib.sha1(f"{candidate['domain']}:{candidate['id']}".encode()).hexdigest()[:8]
    candidate["digest"] = digest
    safe_id = re.sub(r"[^a-z0-9]+", "", candidate["id"].lower())[:36]
    plugin_id = f"opendatasoft.{safe_id}.{digest}"
    field_mapping = {
        "id": candidate.get("idField") or "__index__",
        "latitude": f"{candidate['geoField']}.lat",
        "longitude": f"{candidate['geoField']}.lon",
        "properties": {
            re.sub(r"[^A-Za-z0-9_]", "_", name): name
            for name in candidate.get("propertyFields", [])
        },
    }
    if candidate.get("labelField"):
        field_mapping["label"] = candidate["labelField"]
    # `__index__` is not a source field; the Rust mapper falls back to the stable
    # record index when the path is absent, keeping exports usable without a
    # dataset-specific identifier convention.
    return {
        "id": plugin_id,
        "name": candidate["title"][:120],
        "version": "0.1.0",
        "description": re.sub(r"\s+", " ", candidate["description"])[:800],
        "type": "data-layer",
        "format": "declarative",
        "trust": "unverified",
        "capabilities": ["data:own", "network:fetch"],
        "category": candidate["category"],
        "dataSource": {
            "url": f"https://{candidate['domain']}/api/v2/catalog/datasets/{candidate['id']}/exports/json?limit=5000",
            "method": "GET",
            "pollInterval": 86400000,
            "format": "json-mapped",
        },
        "fieldMapping": field_mapping,
        "rendering": {
            "entityType": "point",
            "color": COLORS.get(candidate["category"], "#22d3ee"),
            "clusterEnabled": True,
            "clusterDistance": 48,
            "maxEntities": 10000,
        },
        "mcpCapabilities": ["point-layer", candidate["category"], "opendatasoft"],
        "x-wwv-source": {
            "packageVersion": 1,
            "license": "source portal terms; verify before redistribution",
            "homepage": f"https://{candidate['domain']}/explore/dataset/{candidate['id']}/",
            "updateStrategy": "poll",
            "generatedBy": "tools/harvest_opendatasoft_sources.py",
            "sourceDomain": candidate["domain"],
            "datasetId": candidate["id"],
            "geoField": candidate["geoField"],
        },
    }


def write_package(candidate):
    manifest = manifest_for(candidate)
    dirname = slugify(f"{candidate['title']}-{candidate['id']}", limit=58) + "-" + candidate["digest"]
    directory = OUT / dirname
    directory.mkdir(parents=True, exist_ok=True)
    (directory / "plugin.json").write_text(json.dumps(manifest, indent=2, sort_keys=True) + "\n")
    (directory / "README.md").write_text(f"""# {manifest['name']}

WorldWideView data-source package generated from an OpenDataSoft portal.

- Plugin ID: `{manifest['id']}`
- Portal: `{candidate['domain']}`
- Dataset: `{candidate['id']}`
- Source: {manifest['x-wwv-source']['homepage']}
- Adapter: explicit OpenDataSoft JSON export mapping (`json-mapped`)

This package is repo-ready: copy it into a private repository and mount or vendor it beneath a directory listed in `WWV_DATA_SOURCE_DIRS`.
""")
    return {
        "id": manifest["id"], "name": manifest["name"], "category": candidate["category"],
        "path": str(directory.relative_to(ROOT)), "domain": candidate["domain"], "datasetId": candidate["id"],
    }, dirname


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--target", type=int, default=250)
    parser.add_argument("--workers", type=int, default=10)
    args = parser.parse_args()
    all_candidates = []
    for domain in DOMAINS:
        rows = candidates_for_domain(domain)
        print(f"{domain}: {len(rows)} geospatial candidates")
        all_candidates.extend(rows)
    deduped = []
    seen = set()
    for row in all_candidates:
        key = (row["domain"], row["id"])
        if key not in seen:
            seen.add(key)
            deduped.append(row)
    valid = []
    with concurrent.futures.ThreadPoolExecutor(max_workers=args.workers) as executor:
        futures = {executor.submit(validate, row): row for row in deduped[: max(args.target * 3, args.target + 30)]}
        for future in concurrent.futures.as_completed(futures):
            result = future.result()
            if result:
                valid.append(result)
                if len(valid) >= args.target:
                    for pending in futures:
                        pending.cancel()
                    break
    OUT.mkdir(parents=True, exist_ok=True)
    entries = []
    current = set()
    for row in valid[: args.target]:
        entry, dirname = write_package(row)
        entries.append(entry)
        current.add(dirname)
    for child in OUT.iterdir():
        if child.is_dir() and child.name not in current:
            for file in child.iterdir():
                file.unlink()
            child.rmdir()
    index = {
        "schema": "wwv-source-index/v1",
        "profile": "generated-opendatasoft",
        "count": len(entries),
        "sources": entries,
    }
    (OUT / "index.json").write_text(json.dumps(index, indent=2, sort_keys=True) + "\n")
    (OUT / "harvest-stats.json").write_text(json.dumps({
        "candidateDatasets": len(deduped), "validatedDatasets": len(valid), "packages": len(entries), "target": args.target,
    }, indent=2, sort_keys=True) + "\n")
    print(f"generated {len(entries)} OpenDataSoft packages")


if __name__ == "__main__":
    main()
