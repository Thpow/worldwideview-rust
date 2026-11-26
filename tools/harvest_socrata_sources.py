#!/usr/bin/env python3
"""Harvest geospatial Socrata open-data datasets into repo-ready packages.

Socrata powers hundreds of government open-data portals. The discovery API is
standardized even though individual dataset schemas vary, so each package uses
WorldWideView's `json-auto` adapter after a live sample proves that coordinates
can be detected without a hand-written parser.
"""
import argparse
import concurrent.futures
import hashlib
import json
import re
import urllib.parse
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "data-sources" / "generated-socrata"
CATALOG = "https://api.us.socrata.com/api/catalog/v1"
USER_AGENT = "WorldWideView-Rust/0.1 (+https://github.com/Thpow/worldwideview-rust)"

TERMS = {
    "natural-disaster": [
        "wildfire", "fire incidents", "earthquake", "flood", "hurricane", "storm damage",
        "severe weather", "emergency incidents", "evacuation", "hazard", "landslide",
        "damage assessment", "floodplain", "flood zone", "tsunami evacuation", "fire perimeter",
        "burn scar", "disaster recovery", "hazard mitigation",
    ],
    "intelligence": [
        "weather station", "air quality", "water quality", "river gauge", "climate", "noise sensor",
        "environmental sensor", "population", "census", "health facility", "hospital", "school",
        "food inspection", "tree inventory", "biodiversity", "species observation", "park",
        "environmental monitoring", "air monitoring", "water monitoring", "stream gauge",
        "groundwater well", "public health clinic", "library", "trail", "wildlife habitat",
        "wetland", "urban forest", "species habitat", "watercourse", "monitoring station",
        "well", "stream", "lake", "river", "mosquito", "invasive species", "forestry",
        "public health", "school locations", "community center", "public art", "cemetery",
        "voting precinct", "polling place", "neighborhood", "zoning", "census tract",
    ],
    "infrastructure": [
        "power", "electric vehicle charging", "bridge", "road condition", "traffic sensor", "transit stop",
        "rail station", "public wifi", "broadband", "water utility", "hydrant", "street light",
        "construction permit", "utility outage", "bike share", "parking sensor",
        "public facility", "municipal building", "electric vehicle charging station", "solar installation",
        "wind turbine", "traffic count", "traffic signal", "intersection", "sidewalk", "bike lane",
        "bus stop", "rail crossing", "culvert", "stormwater", "fire hydrant", "wifi hotspot", "parking lot",
        "transportation", "transit", "bus", "bike", "pedestrian", "street", "road", "parking",
        "water main", "sewer", "drainage", "electric", "energy", "broadband", "fiber",
        "street sweeping", "snow plow", "camera",
    ],
    "maritime": [
        "buoy", "tide", "harbor", "port", "vessel", "marine", "beach water quality", "coastal",
        "marina", "boat ramp", "waterway", "navigation channel", "shoreline", "ferry", "fishing",
        "shellfish", "aquaculture", "ocean observation", "boat", "riverfront", "beach",
    ],
    "aviation": ["airport", "heliport", "runway", "aircraft noise", "drone", "flight path", "airfield"],
    "conflict": [
        "crime incidents", "police calls", "shots fired", "traffic collision", "emergency calls",
        "fire calls", "protest", "border crossing", "security incident",
        "crime", "police incident", "calls for service", "traffic crash", "ems incident",
        "311 service request", "traffic accident", "911 calls", "arrests", "offenses",
        "shootings", "collisions", "crashes",
    ],
    "economic": [
        "agriculture", "farmers market", "business license", "mining", "building permits", "property",
        "workforce", "tourism", "economic development",
        "restaurant inspection", "food establishment", "commercial property", "parcel", "land use",
        "development project", "permit inspection", "market vendor", "building permit",
        "code violation", "housing", "affordable housing", "eviction", "short term rental",
        "liquor license", "cannabis", "restaurant", "licenses", "property assessment", "tax parcel",
    ],
    "space": ["observatory", "satellite", "research station", "ground station", "spaceport"],
}

COLORS = {
    "aviation": "#60a5fa", "maritime": "#0ea5e9", "conflict": "#ef4444",
    "natural-disaster": "#f97316", "infrastructure": "#facc15", "space": "#a855f7",
    "economic": "#fde047", "intelligence": "#22d3ee",
}


def slugify(value, limit=70):
    slug = re.sub(r"[^a-z0-9]+", "-", value.lower()).strip("-")
    return (slug[:limit].strip("-") or "source")


def fetch_json(url, params=None, timeout=20):
    if params:
        url += "?" + urllib.parse.urlencode(params)
    request = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
    with urllib.request.urlopen(request, timeout=timeout) as response:
        return json.load(response)


def search(term):
    try:
        return fetch_json(CATALOG, {
            "q": term,
            "only": "datasets",
            "limit": 100,
            "order": "relevance",
        }, timeout=25).get("results", [])
    except Exception:
        return []


def nested_coordinate(value, depth=0):
    if depth > 4:
        return None
    if isinstance(value, dict):
        lower = {str(k).lower(): v for k, v in value.items()}
        lat = None
        lon = None
        for key in ("latitude", "lat", "latitude_deg", "y"):
            if key in lower:
                try: lat = float(lower[key])
                except (TypeError, ValueError): pass
        for key in ("longitude", "lon", "lng", "long", "longitude_deg", "x"):
            if key in lower:
                try: lon = float(lower[key])
                except (TypeError, ValueError): pass
        if lat is not None and lon is not None and -90 <= lat <= 90 and -180 <= lon <= 180:
            return lat, lon
        for key in ("location", "geometry", "point", "coordinates", "position", "geolocation"):
            if key in lower:
                found = nested_coordinate(lower[key], depth + 1)
                if found:
                    return found
        coordinates = lower.get("coordinates")
        found = nested_coordinate(coordinates, depth + 1)
        if found:
            return found
    elif isinstance(value, (list, tuple)):
        flattened = []
        def walk(v):
            if isinstance(v, (int, float)):
                flattened.append(float(v))
            elif isinstance(v, (list, tuple)):
                for item in v: walk(item)
        walk(value)
        for index in range(0, max(0, len(flattened) - 1), 2):
            lon, lat = flattened[index], flattened[index + 1]
            if -90 <= lat <= 90 and -180 <= lon <= 180:
                return lat, lon
    return None


def validate(candidate):
    domain = candidate["domain"]
    resource_id = candidate["resource_id"]
    url = f"https://{domain}/resource/{resource_id}.json"
    try:
        rows = fetch_json(url, {"$limit": 3}, timeout=18)
    except Exception:
        return None
    if not isinstance(rows, list) or not rows:
        return None
    if not any(nested_coordinate(row) for row in rows[:3]):
        return None
    return candidate


def candidates():
    by_key = {}
    queries = [
        (category, term)
        for category, terms in TERMS.items()
        for term in terms
    ]
    with concurrent.futures.ThreadPoolExecutor(max_workers=12) as executor:
        search_results = list(executor.map(lambda query: search(query[1]), queries))
    for (category, term), rows in zip(queries, search_results):
        for row in rows:
            resource = row.get("resource", {})
            if resource.get("type") != "dataset":
                continue
            domain = row.get("metadata", {}).get("domain")
            resource_id = resource.get("id")
            if not domain or not resource_id:
                continue
            fields = [str(x).lower() for x in resource.get("columns_field_name", [])]
            types = {str(x).lower() for x in resource.get("columns_datatype", [])}
            geo_hint = "point" in types or any(
                field in fields for field in (
                    "latitude", "longitude", "lat", "lon", "lng", "location", "geolocation", "geom", "the_geom",
                )
            )
            if not geo_hint:
                continue
            key = (domain, resource_id)
            views = resource.get("page_views", {}).get("page_views_total", 0) or 0
            score = int(views) + (100000 if resource.get("provenance") == "official" else 0)
            existing = by_key.get(key)
            if existing and existing["score"] >= score:
                continue
            by_key[key] = {
                "domain": domain,
                "resource_id": resource_id,
                "name": resource.get("name") or resource_id,
                "description": resource.get("description") or f"Socrata open dataset {resource_id}.",
                "updated_at": resource.get("updatedAt"),
                "category": category,
                "term": term,
                "score": score,
                "permalink": row.get("permalink") or row.get("link"),
            }
    return sorted(by_key.values(), key=lambda item: item["score"], reverse=True)


def manifest_for(candidate):
    digest = hashlib.sha1(f"{candidate['domain']}:{candidate['resource_id']}".encode()).hexdigest()[:8]
    plugin_id = f"socrata.{candidate['resource_id'].replace('-', '')}.{digest}"
    category = candidate["category"]
    liveish = any(word in candidate["term"] for word in ("incident", "calls", "traffic", "outage", "sensor"))
    poll_ms = 300000 if liveish else 3600000
    return {
        "id": plugin_id,
        "name": candidate["name"][:120],
        "version": "0.1.0",
        "description": candidate["description"][:800].replace("\n", " "),
        "type": "data-layer",
        "format": "declarative",
        "trust": "unverified",
        "capabilities": ["data:own", "network:fetch"],
        "category": category,
        "dataSource": {
            "url": f"https://{candidate['domain']}/resource/{candidate['resource_id']}.json?$limit=5000",
            "method": "GET",
            "pollInterval": poll_ms,
            "format": "json",
        },
        "rendering": {
            "entityType": "point",
            "color": COLORS.get(category, "#22d3ee"),
            "clusterEnabled": True,
            "clusterDistance": 48,
            "maxEntities": 5000,
        },
        "mcpCapabilities": ["point-layer", category, "socrata-open-data"],
        "x-wwv-source": {
            "packageVersion": 1,
            "license": "source portal terms; verify before redistribution",
            "homepage": candidate.get("permalink") or f"https://{candidate['domain']}/resource/{candidate['resource_id']}.json",
            "updateStrategy": "poll",
            "generatedBy": "tools/harvest_socrata_sources.py",
            "sourceDomain": candidate["domain"],
            "socrataResourceId": candidate["resource_id"],
            "discoveredByTerm": candidate["term"],
        },
    }


def write_package(candidate):
    manifest = manifest_for(candidate)
    slug = slugify(candidate["name"], limit=58) + "-" + candidate["resource_id"].replace("-", "")
    package_dir = OUT / slug
    package_dir.mkdir(parents=True, exist_ok=True)
    (package_dir / "plugin.json").write_text(json.dumps(manifest, indent=2, sort_keys=True) + "\n")
    (package_dir / "README.md").write_text(f"""# {manifest['name']}

WorldWideView data-source package generated from the Socrata open-data discovery catalog.

- Plugin ID: `{manifest['id']}`
- Source: {manifest['x-wwv-source']['homepage']}
- Portal domain: `{candidate['domain']}`
- Resource ID: `{candidate['resource_id']}`
- Discovery term: `{candidate['term']}`
- Adapter: auto-detected JSON point records (`json-auto` behavior through the generic JSON parser)
- License: {manifest['x-wwv-source']['license']}

This package is repo-ready: copy this directory into a private repository and mount or vendor it under a directory listed in `WWV_DATA_SOURCE_DIRS`.
""")
    return {
        "id": manifest["id"], "name": manifest["name"], "category": candidate["category"],
        "path": str(package_dir.relative_to(ROOT)), "domain": candidate["domain"],
        "resourceId": candidate["resource_id"], "updatedAt": candidate.get("updated_at"),
    }


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--target", type=int, default=250)
    parser.add_argument("--workers", type=int, default=16)
    args = parser.parse_args()
    rows = candidates()
    print(f"discovered {len(rows)} geospatial-looking Socrata candidates")
    OUT.mkdir(parents=True, exist_ok=True)
    valid = []
    validate_pool = rows[: max(args.target * 4, args.target + 40)]
    with concurrent.futures.ThreadPoolExecutor(max_workers=args.workers) as executor:
        futures = {executor.submit(validate, row): row for row in validate_pool}
        try:
            for future in concurrent.futures.as_completed(futures):
                result = future.result()
                if result:
                    valid.append(result)
                    if len(valid) >= args.target:
                        for pending in futures:
                            pending.cancel()
                        break
        except KeyboardInterrupt:
            raise
    entries = []
    seen = set()
    for row in sorted(valid, key=lambda item: item["score"], reverse=True):
        key = (row["domain"], row["resource_id"])
        if key in seen:
            continue
        seen.add(key)
        entries.append(write_package(row))
    current = {str(Path(entry["path"]).name) for entry in entries}
    for child in OUT.iterdir() if OUT.exists() else []:
        if child.is_dir() and child.name not in current:
            for file in child.iterdir():
                file.unlink()
            child.rmdir()

    index = {
        "schema": "wwv-source-index/v1",
        "profile": "generated-socrata",
        "count": len(entries),
        "sources": entries,
    }
    (OUT / "index.json").write_text(json.dumps(index, indent=2, sort_keys=True) + "\n")
    (OUT / "harvest-stats.json").write_text(json.dumps({
        "candidateDatasets": len(rows),
        "validatedDatasets": len(valid),
        "packages": len(entries),
        "target": args.target,
    }, indent=2, sort_keys=True) + "\n")
    print(f"generated {len(entries)} Socrata packages under {OUT}")


if __name__ == "__main__":
    main()
