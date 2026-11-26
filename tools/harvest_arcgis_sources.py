#!/usr/bin/env python3
"""Harvest public ArcGIS Feature Services into repo-ready WorldWideView packages.

The long-tail scaling strategy is deliberate: ArcGIS FeatureServer is a common
open-data protocol used by thousands of public agencies. One Rust format adapter
(`arcgis-json`) therefore integrates many independently operated datasets without
hand-writing a parser for each repository. Re-running this script refreshes the
generated package catalog in place.
"""
import argparse
import concurrent.futures
import hashlib
import json
import re
import time
import urllib.parse
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "data-sources" / "generated"
ARCGIS_SEARCH = "https://www.arcgis.com/sharing/rest/search"
USER_AGENT = "WorldWideView-Rust/0.1 (+https://github.com/Thpow/worldwideview-rust)"

# Broad thematic coverage. Terms are intentionally overlapping; dedupe happens by
# ArcGIS item id and layer id. Popular, actively maintained services rise first
# because search results are sorted by view count.
QUERIES = {
    "natural-disaster": [
        "wildfire", "current wildfires", "fire perimeter", "thermal hotspot", "earthquake",
        "volcano", "tsunami", "hurricane", "cyclone", "typhoon", "flood", "flash flood",
        "drought", "landslide", "severe weather", "storm", "avalanche", "disaster", "emergency",
        "hazard", "evacuation", "burn scar", "smoke", "lightning", "tornado", "volcanic ash",
    ],
    "intelligence": [
        "weather station", "rainfall", "precipitation", "temperature", "snow", "glacier",
        "sea ice", "air quality", "water quality", "climate", "river gauge", "stream gauge",
        "soil moisture", "drought monitor", "population", "city", "settlement", "census",
        "health", "hospital", "school", "education", "disease", "outbreak", "vaccination",
        "food insecurity", "poverty", "refugee", "displacement", "humanitarian", "protected area",
        "biodiversity", "species", "habitat", "ecosystem", "wetland", "forest", "mountain",
        "river", "lake", "geology", "mineral", "mine", "fault",
    ],
    "infrastructure": [
        "power plant", "electric grid", "substation", "transmission line", "pipeline", "dam",
        "bridge", "tunnel", "railway", "railroad", "transit", "road", "traffic", "port",
        "airport", "runway", "data center", "broadband", "cell tower", "utility", "water utility",
        "sewer", "wastewater", "internet exchange", "fiber", "energy", "solar farm", "wind farm",
        "nuclear", "oil gas", "charging station",
    ],
    "maritime": [
        "ocean", "buoy", "tide", "marine", "shipping", "vessel", "port", "harbor", "fisheries",
        "coral", "sea level", "iceberg", "navigation", "maritime", "coastal", "tsunami buoy",
    ],
    "aviation": [
        "airport", "aircraft", "flight", "airspace", "aviation", "runway", "navaid", "heliport",
        "air traffic", "drone", "uas",
    ],
    "conflict": [
        "conflict", "protest", "crime", "incident", "police", "emergency calls", "border",
        "military", "terrorism", "security incident", "shooting", "violence", "war",
    ],
    "space": [
        "satellite", "launch", "spaceport", "observatory", "research station", "space weather",
    ],
    "economic": [
        "agriculture", "crop", "livestock", "farm", "economic", "business", "market", "trade",
        "tourism", "employment", "industry", "mining",
    ],
}

COLORS = {
    "aviation": "#60a5fa",
    "maritime": "#0ea5e9",
    "military": "#f43f5e",
    "conflict": "#ef4444",
    "natural-disaster": "#f97316",
    "infrastructure": "#facc15",
    "space": "#a855f7",
    "cyber": "#10b981",
    "economic": "#fde047",
    "intelligence": "#22d3ee",
    "custom": "#94a3b8",
}


def slugify(value, limit=72):
    slug = re.sub(r"[^a-z0-9]+", "-", value.lower()).strip("-")
    return (slug[:limit].strip("-") or "source")


def fetch_json(url, timeout=20):
    request = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
    with urllib.request.urlopen(request, timeout=timeout) as response:
        return json.load(response)


def search_arcgis(term, pages=2, page_size=100):
    quoted = term.replace('"', '')
    query = f'type:"Feature Service" AND (title:"{quoted}" OR tags:"{quoted}" OR snippet:"{quoted}")'
    items = []
    for page in range(pages):
        params = urllib.parse.urlencode({
            "q": query,
            "f": "json",
            "num": page_size,
            "start": page * page_size + 1,
            "sortField": "numViews",
            "sortOrder": "desc",
        })
        try:
            payload = fetch_json(f"{ARCGIS_SEARCH}?{params}", timeout=25)
        except Exception:
            break
        batch = payload.get("results", [])
        items.extend(batch)
        if len(batch) < page_size:
            break
        time.sleep(0.06)
    return items


def service_metadata(item):
    url = item.get("url")
    if not url or "/FeatureServer" not in url:
        return None
    service_url = url.rstrip("/")
    try:
        meta = fetch_json(service_url + "?" + urllib.parse.urlencode({"f": "json"}), timeout=20)
    except Exception:
        return None
    layers = []
    for layer in meta.get("layers", []):
        if layer.get("type") not in (None, "Feature Layer"):
            continue
        geometry = layer.get("geometryType")
        if geometry not in ("esriGeometryPoint", "esriGeometryMultipoint", "esriGeometryPolyline", "esriGeometryPolygon"):
            continue
        layer_id = layer.get("id")
        if layer_id is None:
            continue
        layers.append({
            "id": layer_id,
            "name": layer.get("name") or f"Layer {layer_id}",
            "geometryType": geometry,
            "defaultVisibility": bool(layer.get("defaultVisibility", True)),
        })
    if not layers:
        return None
    return {"service_url": service_url, "service": meta, "layers": layers}


def choose_layer(layers, include_nonpoint=False):
    def priority(layer):
        geometry = layer["geometryType"]
        geometry_rank = {
            "esriGeometryPoint": 0,
            "esriGeometryMultipoint": 1,
            "esriGeometryPolyline": 2 if include_nonpoint else 99,
            "esriGeometryPolygon": 3 if include_nonpoint else 99,
        }.get(geometry, 99)
        return (geometry_rank, not layer["defaultVisibility"])
    ranked = sorted(layers, key=priority)
    if not ranked or priority(ranked[0])[0] == 99:
        return None
    return ranked[0]


def package_for(item, metadata, category, include_nonpoint=False):
    layer = choose_layer(metadata["layers"], include_nonpoint)
    if layer is None:
        return None
    item_id = item["id"]
    layer_id = layer["id"]
    service_url = metadata["service_url"]
    max_records = metadata["service"].get("maxRecordCount") or 2000
    try:
        max_records = max(100, min(int(max_records), 2000))
    except Exception:
        max_records = 2000
    query = {
        "where": "1=1",
        "outFields": "*",
        "returnGeometry": "true",
        "outSR": "4326",
        "f": "json",
        "resultRecordCount": max_records,
    }
    query_url = f"{service_url}/{layer_id}/query?{urllib.parse.urlencode(query)}"
    service_name = service_url.rsplit("/", 2)[-2] if "/services/" in service_url else service_url.rstrip("/").rsplit("/", 1)[-1]
    readable = slugify(f"{item.get('title') or service_name}-{layer['name']}-{item_id[:8]}-l{layer_id}")
    plugin_id = f"arcgis.{item_id[:12]}.l{layer_id}"
    title = item.get("title") or service_name
    layer_name = layer["name"]
    geometry = layer["geometryType"].replace("esriGeometry", "").lower()
    poll = 900000 if item.get("owner") == "esri_livefeeds2" else 86400000
    description_bits = [f"ArcGIS FeatureServer layer '{layer_name}' from '{title}'."]
    if item.get("snippet"):
        description_bits.append(re.sub(r"\s+", " ", str(item["snippet"]))[:350])
    source = {
        "id": plugin_id,
        "name": f"{title}: {layer_name}"[:120],
        "version": "0.1.0",
        "description": " ".join(description_bits),
        "type": "data-layer",
        "format": "declarative",
        "trust": "unverified",
        "capabilities": ["data:own", "network:fetch"],
        "category": category,
        "dataSource": {
            "url": query_url,
            "method": "GET",
            "pollInterval": poll,
            "format": "arcgis-json",
        },
        "rendering": {
            "entityType": "point",
            "color": COLORS.get(category, COLORS["custom"]),
            "clusterEnabled": max_records > 100,
            "clusterDistance": 48,
            "maxEntities": max_records,
        },
        "mcpCapabilities": ["point-layer", category, f"arcgis-{geometry}"],
        "x-wwv-source": {
            "packageVersion": 1,
            "upstreamType": "arcgis-feature-layer",
            "arcgisItemId": item_id,
            "arcgisLayerId": layer_id,
            "owner": item.get("owner"),
            "serviceUrl": service_url,
            "layerName": layer_name,
            "geometryType": layer["geometryType"],
            "homepage": f"https://www.arcgis.com/home/item.html?id={item_id}",
            "license": "see upstream item/service terms",
            "modified": item.get("modified"),
            "numViews": item.get("numViews", 0),
            "updateStrategy": "poll",
            "generatedBy": "tools/harvest_arcgis_sources.py",
        },
    }
    return readable, source


def write_package(directory, source):
    directory.mkdir(parents=True, exist_ok=True)
    (directory / "plugin.json").write_text(json.dumps(source, indent=2, sort_keys=True) + "\n")
    meta = source["x-wwv-source"]
    readme = f"""# {source['name']}

WorldWideView Rust data-source package for `{source['id']}`.

{source['description']}

- ArcGIS item: {meta['homepage']}
- Service: {meta['serviceUrl']}
- Layer: `{meta['layerName']}` (`{meta['geometryType']}`)
- Owner: `{meta.get('owner') or 'unknown'}`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
"""
    (directory / "README.md").write_text(readme)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--target", type=int, default=1000)
    parser.add_argument("--pages-per-term", type=int, default=2)
    parser.add_argument("--workers", type=int, default=12)
    parser.add_argument("--prune-stale", action="store_true")
    parser.add_argument("--include-nonpoint", action="store_true", default=True)
    args = parser.parse_args()

    candidates = {}
    term_hits = {}
    for category, terms in QUERIES.items():
        for term in terms:
            for item in search_arcgis(term, pages=args.pages_per_term):
                if item.get("access", "public") != "public" or not item.get("url"):
                    continue
                item_id = item.get("id")
                if not item_id:
                    continue
                current = candidates.get(item_id)
                if current is None or item.get("numViews", 0) > current[0].get("numViews", 0):
                    candidates[item_id] = (item, category)
                term_hits[term] = term_hits.get(term, 0) + 1

    ranked = sorted(candidates.values(), key=lambda pair: pair[0].get("numViews", 0), reverse=True)
    print(f"discovered {len(ranked)} unique candidate services")
    selected = ranked[: max(args.target * 3, args.target)]

    results = []
    with concurrent.futures.ThreadPoolExecutor(max_workers=args.workers) as executor:
        future_map = {
            executor.submit(service_metadata, item): (item, category)
            for item, category in selected
        }
        for future in concurrent.futures.as_completed(future_map):
            item, category = future_map[future]
            try:
                metadata = future.result()
            except Exception:
                metadata = None
            if metadata:
                results.append((item, category, metadata))
    print(f"resolved {len(results)} services with usable feature layers")

    results.sort(key=lambda row: row[0].get("numViews", 0), reverse=True)
    OUT.mkdir(parents=True, exist_ok=True)
    packages = []
    seen_dirs = set()
    for item, category, metadata in results:
        package = package_for(item, metadata, category, include_nonpoint=args.include_nonpoint)
        if package is None:
            continue
        dirname, source = package
        if dirname in seen_dirs:
            dirname = f"{dirname}-{hashlib.sha1(source['id'].encode()).hexdigest()[:6]}"
        seen_dirs.add(dirname)
        write_package(OUT / dirname, source)
        packages.append({
            "id": source["id"],
            "path": f"data-sources/generated/{dirname}",
            "name": source["name"],
            "category": category,
            "format": "arcgis-json",
            "owner": source["x-wwv-source"].get("owner"),
            "geometryType": source["x-wwv-source"]["geometryType"],
            "numViews": source["x-wwv-source"]["numViews"],
        })
        if len(packages) >= args.target:
            break

    if args.prune_stale:
        current = {entry["path"].split("/")[-1] for entry in packages}
        for child in OUT.iterdir() if OUT.exists() else []:
            if child.is_dir() and child.name not in current:
                for file in child.iterdir():
                    file.unlink()
                child.rmdir()

    entries = []
    for path in sorted(OUT.glob("*/plugin.json")):
        try:
            source = json.loads(path.read_text())
        except Exception:
            continue
        meta = source.get("x-wwv-source", {})
        entries.append({
            "id": source["id"],
            "path": str(path.parent.relative_to(ROOT)),
            "name": source["name"],
            "category": source.get("category"),
            "format": "arcgis-json",
            "owner": meta.get("owner"),
            "geometryType": meta.get("geometryType"),
            "numViews": meta.get("numViews"),
        })

    index = {
        "schema": "wwv-data-source-index/v1",
        "count": len(entries),
        "target": args.target,
        "packages": entries,
    }
    (OUT / "index.json").write_text(json.dumps(index, indent=2, sort_keys=True) + "\n")
    stats = {
        "candidateServices": len(ranked),
        "resolvedServices": len(results),
        "packages": len(entries),
        "resolvedThisRun": len(packages),
        "categories": {category: sum(1 for p in packages if p["category"] == category) for category in QUERIES},
        "generatedAtUnix": int(time.time()),
    }
    (OUT / "harvest-stats.json").write_text(json.dumps(stats, indent=2, sort_keys=True) + "\n")
    print(json.dumps(stats, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()
