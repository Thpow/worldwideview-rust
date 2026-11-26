#!/usr/bin/env python3
"""Harvest CKAN-catalogued ArcGIS services not already indexed by ArcGIS Online."""
import argparse
import concurrent.futures
import hashlib
import json
import re
import urllib.parse
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "data-sources" / "generated-ckan-arcgis"
USER_AGENT = "WorldWideView-Rust/0.1 (+https://github.com/Thpow/worldwideview-rust)"
PORTALS = {
    "uk-gov": "https://data.gov.uk/api/3/action/package_search",
    "au-gov": "https://data.gov.au/data/api/3/action/package_search",
}
COLORS = {
    "aviation": "#60a5fa", "maritime": "#0ea5e9", "conflict": "#ef4444",
    "natural-disaster": "#f97316", "infrastructure": "#facc15", "space": "#a855f7",
    "economic": "#fde047", "intelligence": "#22d3ee",
}


def slugify(value, limit=64):
    slug = re.sub(r"[^a-z0-9]+", "-", value.lower()).strip("-")
    return (slug[:limit].strip("-") or "source")


def fetch_json(url, params=None, timeout=25):
    if params:
        url += ("&" if "?" in url else "?") + urllib.parse.urlencode(params)
    request = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
    with urllib.request.urlopen(request, timeout=timeout) as response:
        return json.load(response)


def category_for(title, tags):
    text = (title + " " + " ".join(tags)).lower()
    tests = [
        ("natural-disaster", ["fire", "flood", "storm", "earthquake", "risk", "emergency", "hazard", "avalanche"]),
        ("maritime", ["water", "river", "marine", "coast", "port", "ocean", "catchment", "beach"]),
        ("aviation", ["airport", "aviation", "flight", "airspace"]),
        ("conflict", ["crime", "police", "accident", "security", "incident"]),
        ("economic", ["business", "economic", "agriculture", "farm", "tourism", "employment", "market"]),
        ("infrastructure", ["road", "transport", "bridge", "energy", "utility", "school", "hospital", "rail", "traffic", "infrastructure"]),
    ]
    for category, words in tests:
        if any(word in text for word in words):
            return category
    return "intelligence"


def portal_candidates(portal, endpoint, pages):
    rows = []
    for page in range(pages):
        try:
            payload = fetch_json(endpoint, {
                "rows": 100,
                "start": page * 100,
                "sort": "metadata_modified desc",
                "fq": 'res_format:"ArcGIS GeoServices REST API"',
            })
        except Exception:
            break
        result = payload.get("result", {})
        batch = result.get("results", [])
        for package in batch:
            resources = package.get("resources", [])
            resource = next((
                item for item in resources
                if item.get("url") and (
                    "arcgis" in str(item.get("format", "")).lower()
                    or re.search(r"/(FeatureServer|MapServer)(/\d+)?/?(?:\?|$)", item["url"])
                )
            ), None)
            if not resource:
                continue
            tags = [tag.get("name", "") for tag in package.get("tags", [])]
            title = package.get("title") or package.get("name") or "ArcGIS service"
            rows.append({
                "portal": portal,
                "packageName": package.get("name") or package.get("id") or title,
                "title": title,
                "notes": re.sub(r"<[^>]+>", " ", package.get("notes") or "CKAN-catalogued ArcGIS service."),
                "tags": tags,
                "license": package.get("license_title") or package.get("license_id") or "see upstream terms",
                "resourceUrl": resource["url"].split("?")[0].rstrip("/"),
                "resourceName": resource.get("name") or title,
                "homepage": package.get("url") or "",
                "category": category_for(title, tags),
            })
        if len(batch) < 100:
            break
    return rows


def arcgis_parts(url):
    match = re.match(r"^(.*?/(?:FeatureServer|MapServer))(?:/(\d+))?$", url, re.I)
    if not match:
        return None
    return match.group(1), int(match.group(2)) if match.group(2) is not None else None


def choose_layer(metadata):
    layers = metadata.get("layers") or []
    if not layers:
        return None
    preferred = ["esriGeometryPoint", "esriGeometryMultipoint", "esriGeometryPolyline", "esriGeometryPolygon"]
    details = []
    for layer in layers[:20]:
        try:
            info = fetch_json(f"{metadata['serviceUrl']}/{layer['id']}", {"f": "json"}, timeout=15)
        except Exception:
            continue
        geometry = info.get("geometryType")
        if geometry:
            details.append((preferred.index(geometry) if geometry in preferred else 99, layer["id"], info))
    if not details:
        return None
    details.sort(key=lambda row: row[0])
    return details[0][1], details[0][2]


def resolve_candidate(row):
    parts = arcgis_parts(row["resourceUrl"])
    if not parts:
        return None
    service_url, layer_id = parts
    try:
        if layer_id is None:
            service = fetch_json(service_url, {"f": "json"}, timeout=20)
            service["serviceUrl"] = service_url
            chosen = choose_layer(service)
            if not chosen:
                return None
            layer_id, layer = chosen
        else:
            layer = fetch_json(f"{service_url}/{layer_id}", {"f": "json"}, timeout=20)
    except Exception:
        return None
    if not layer.get("geometryType") or not layer.get("fields"):
        return None
    query = {
        "where": "1=1", "outFields": "*", "returnGeometry": "true", "outSR": "4326",
        "f": "json", "resultRecordCount": 1,
    }
    query_base = f"{service_url}/{layer_id}/query"
    try:
        sample = fetch_json(query_base, query, timeout=25)
    except Exception:
        return None
    features = sample.get("features")
    if not isinstance(features, list) or not features or not features[0].get("geometry"):
        return None
    row = dict(row)
    row.update({
        "serviceUrl": service_url,
        "layerId": layer_id,
        "layerName": layer.get("name") or row["resourceName"],
        "geometryType": layer["geometryType"],
        "queryBase": query_base,
    })
    return row


def existing_arcgis_layers():
    used = set()
    for path in (ROOT / "data-sources" / "generated").glob("*/plugin.json"):
        try:
            source = json.loads(path.read_text()).get("x-wwv-source", {})
            if source.get("serviceUrl") and source.get("arcgisLayerId") is not None:
                used.add((source["serviceUrl"].rstrip("/"), int(source["arcgisLayerId"])))
        except Exception:
            pass
    return used


def manifest_for(row):
    digest = hashlib.sha1(f"{row['serviceUrl']}/{row['layerId']}".encode()).hexdigest()[:10]
    portal_slug = slugify(row["portal"], 20).replace("-", "")
    plugin_id = f"ckan-arcgis.{portal_slug}.{digest}"
    query = {
        "where": "1=1", "outFields": "*", "returnGeometry": "true", "outSR": "4326",
        "f": "json", "resultRecordCount": 2000,
    }
    query_url = row["queryBase"] + "?" + urllib.parse.urlencode(query)
    geometry = row["geometryType"].replace("esriGeometry", "").lower()
    return {
        "id": plugin_id,
        "name": f"{row['title']}: {row['layerName']}"[:120],
        "version": "0.1.0",
        "description": re.sub(r"\s+", " ", row["notes"])[:800],
        "type": "data-layer",
        "format": "declarative",
        "trust": "unverified",
        "capabilities": ["data:own", "network:fetch"],
        "category": row["category"],
        "dataSource": {"url": query_url, "method": "GET", "pollInterval": 86400000, "format": "arcgis-json"},
        "rendering": {
            "entityType": "point",
            "color": COLORS.get(row["category"], "#22d3ee"),
            "clusterEnabled": True,
            "clusterDistance": 48,
            "maxEntities": 2000,
        },
        "mcpCapabilities": ["point-layer", row["category"], f"arcgis-{geometry}", "ckan"],
        "x-wwv-source": {
            "packageVersion": 1,
            "upstreamType": "ckan-arcgis-feature-layer",
            "portal": row["portal"],
            "ckanPackage": row["packageName"],
            "serviceUrl": row["serviceUrl"],
            "arcgisLayerId": row["layerId"],
            "layerName": row["layerName"],
            "geometryType": row["geometryType"],
            "license": row["license"],
            "homepage": row["homepage"] or row["resourceUrl"],
            "updateStrategy": "poll",
            "generatedBy": "tools/harvest_ckan_arcgis_sources.py",
        },
    }


def write_package(row):
    manifest = manifest_for(row)
    dirname = slugify(row["title"], limit=54) + "-" + row["ckanPackageKey"]
    directory = OUT / dirname
    directory.mkdir(parents=True, exist_ok=True)
    (directory / "plugin.json").write_text(json.dumps(manifest, indent=2, sort_keys=True) + "\n")
    (directory / "README.md").write_text(f"""# {manifest['name']}

WorldWideView data-source package generated from a CKAN catalog ArcGIS resource.

- Plugin ID: `{manifest['id']}`
- Portal: `{row['portal']}`
- CKAN package: `{row['packageName']}`
- Service: {row['serviceUrl']}/{row['layerId']}
- License/terms: {row['license']}
- Adapter: capped ArcGIS FeatureServer query (`arcgis-json`)

This package is repo-ready: copy it into a private repository and mount or vendor it beneath a directory listed in `WWV_DATA_SOURCE_DIRS`.
""")
    return {
        "id": manifest["id"], "name": manifest["name"], "category": row["category"],
        "path": str(directory.relative_to(ROOT)), "portal": row["portal"], "serviceUrl": row["serviceUrl"],
        "layerId": row["layerId"],
    }, dirname


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--target", type=int, default=250)
    parser.add_argument("--pages-per-portal", type=int, default=3)
    parser.add_argument("--workers", type=int, default=16)
    args = parser.parse_args()
    candidates = []
    for portal, endpoint in PORTALS.items():
        rows = portal_candidates(portal, endpoint, args.pages_per_portal)
        print(f"{portal}: {len(rows)} ArcGIS resource candidates")
        candidates.extend(rows)
    deduped = []
    seen = set()
    for row in candidates:
        if row["resourceUrl"] not in seen:
            seen.add(row["resourceUrl"])
            deduped.append(row)
    resolved = []
    with concurrent.futures.ThreadPoolExecutor(max_workers=args.workers) as executor:
        futures = {executor.submit(resolve_candidate, row): row for row in deduped}
        for future in concurrent.futures.as_completed(futures):
            try:
                row = future.result()
            except Exception:
                row = None
            if row:
                resolved.append(row)
    used = existing_arcgis_layers()
    unique = []
    for row in resolved:
        key = (row["serviceUrl"].rstrip("/"), row["layerId"])
        if key not in used:
            used.add(key)
            unique.append(row)
    OUT.mkdir(parents=True, exist_ok=True)
    entries = []
    current = set()
    for row in unique[: args.target]:
        row["ckanPackageKey"] = hashlib.sha1(f"{row['serviceUrl']}/{row['layerId']}".encode()).hexdigest()[:8]
        entry, dirname = write_package(row)
        entries.append(entry)
        current.add(dirname)
    for child in OUT.iterdir():
        if child.is_dir() and child.name not in current:
            for file in child.iterdir():
                file.unlink()
            child.rmdir()
    (OUT / "index.json").write_text(json.dumps({
        "schema": "wwv-source-index/v1", "profile": "generated-ckan-arcgis", "count": len(entries), "sources": entries,
    }, indent=2, sort_keys=True) + "\n")
    (OUT / "harvest-stats.json").write_text(json.dumps({
        "candidateResources": len(deduped), "resolvedServices": len(resolved), "newServices": len(unique),
        "packages": len(entries), "target": args.target,
    }, indent=2, sort_keys=True) + "\n")
    print(f"generated {len(entries)} CKAN ArcGIS packages")


if __name__ == "__main__":
    main()
