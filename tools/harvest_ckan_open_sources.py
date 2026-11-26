#!/usr/bin/env python3
"""Harvest directly usable geospatial resources from CKAN open-data portals.

This complements the CKAN ArcGIS harvester by targeting the standardized CKAN
DataStore API plus direct GeoJSON/CSV/JSON resources. Live samples are checked
before a package is written so the generated catalog stays loadable by the
existing generic WorldWideView adapters.
"""
import argparse
import concurrent.futures
import csv
import functools
import hashlib
import html
import io
import json
import re
import time
import threading
import urllib.parse
import urllib.request
import xml.etree.ElementTree as ET
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "data-sources" / "generated-ckan-open"
USER_AGENT = "WorldWideView-Rust/0.1 (+https://github.com/Thpow/worldwideview-rust)"

PORTALS = {
    "canada": "https://open.canada.ca/data/en/api/3/action/package_search",
    "australia": "https://data.gov.au/data/api/3/action/package_search",
    "uk": "https://data.gov.uk/api/3/action/package_search",
    "switzerland": "https://opendata.swiss/api/3/action/package_search",
    "queensland": "https://data.qld.gov.au/api/3/action/package_search",
    "south-australia": "https://data.sa.gov.au/data/api/3/action/package_search",
    "new-south-wales": "https://data.nsw.gov.au/data/api/3/action/package_search",
    "victoria": "https://discover.data.vic.gov.au/api/3/action/package_search",
    "northern-territory": "https://data.nt.gov.au/api/3/action/package_search",
    "british-columbia": "https://catalogue.data.gov.bc.ca/api/3/action/package_search",
    "alberta": "https://open.alberta.ca/api/3/action/package_search",
    "toronto": "https://ckan0.cf.opendata.inter.prod-toronto.ca/api/3/action/package_search",
    "boston": "https://data.boston.gov/api/3/action/package_search",
    "mekong": "https://data.opendevelopmentmekong.net/api/3/action/package_search",
    "israel": "https://data.gov.il/api/3/action/package_search",
    "ireland": "https://data.gov.ie/api/3/action/package_search",
    "latvia": "https://data.gov.lv/api/3/action/package_search",
    "uruguay": "https://catalogodatos.gub.uy/api/3/action/package_search",
    "chile": "https://datos.gob.cl/api/3/action/package_search",
    "hdx": "https://data.humdata.org/api/3/action/package_search",
    "openafrica": "https://open.africa/api/3/action/package_search",
    "energydata": "https://energydata.info/api/3/action/package_search",
}

TERMS = {
    "natural-disaster": [
        "wildfire", "fire incident", "earthquake", "flood", "floodplain", "storm", "cyclone",
        "emergency", "hazard", "landslide", "tsunami", "bushfire", "disaster",
    ],
    "intelligence": [
        "weather station", "air quality", "water quality", "river gauge", "groundwater", "climate",
        "environmental monitoring", "hospital", "school", "library", "park", "trail", "wetland",
        "species", "biodiversity", "tree", "population", "census", "noise", "monitoring station",
    ],
    "infrastructure": [
        "bridge", "road", "traffic", "transit stop", "bus stop", "railway", "cycle", "sidewalk",
        "power", "substation", "renewable energy", "water utility", "stormwater", "hydrant",
        "street light", "public wifi", "charging station", "public facility", "culvert",
    ],
    "maritime": [
        "buoy", "tide", "port", "harbour", "harbor", "marine", "coastal", "shoreline",
        "boat ramp", "ferry", "fishing", "waterway", "ocean", "vessel",
    ],
    "aviation": ["airport", "airfield", "heliport", "runway", "aviation", "flight path"],
    "conflict": [
        "crime", "police", "incident", "traffic crash", "collision", "emergency calls",
        "fire calls", "offence", "offense",
    ],
    "economic": [
        "agriculture", "farm", "business", "market", "tourism", "employment", "permit",
        "property", "land use", "development", "mining",
    ],
    "space": ["observatory", "satellite", "ground station", "spaceport"],
}

COLORS = {
    "aviation": "#60a5fa", "maritime": "#0ea5e9", "conflict": "#ef4444",
    "natural-disaster": "#f97316", "infrastructure": "#facc15", "space": "#a855f7",
    "economic": "#fde047", "intelligence": "#22d3ee",
}

LAT_NAMES = {
    "latitude", "lat", "latitude_deg", "lat_deg", "y", "latdd", "decimal_latitude",
    "dec_lat", "latitude_decimal", "site_latitude", "stop_lat",
}
LON_NAMES = {
    "longitude", "lon", "lng", "long", "longitude_deg", "lon_deg", "x", "londd",
    "decimal_longitude", "dec_long", "dec_lon", "longitude_decimal", "site_longitude", "stop_lon",
}
ID_NAMES = ("id", "objectid", "uuid", "guid", "ident", "site_id", "station_id")
LABEL_NAMES = ("name", "title", "label", "site_name", "station", "station_name", "stop_name")
TIME_NAMES = ("timestamp", "time", "date", "datetime", "updated", "updated_at", "created", "created_at")


def localized(value, fallback=""):
    if isinstance(value, dict):
        for key in ("en", "fr", "de", "it", "es", "nl"):
            if value.get(key):
                return str(value[key])
        for item in value.values():
            if item:
                return str(item)
        return fallback
    if value is None:
        return fallback
    return str(value)


def slugify(value, limit=64):
    slug = re.sub(r"[^a-z0-9]+", "-", value.lower()).strip("-")
    return (slug[:limit].strip("-") or "source")


def fetch_json(url, params=None, timeout=20):
    if params:
        url += ("&" if "?" in url else "?") + urllib.parse.urlencode(params)
    request = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
    with urllib.request.urlopen(request, timeout=timeout) as response:
        return json.load(response)


def fetch_bytes(url, limit=512 * 1024, timeout=18):
    request = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
    with urllib.request.urlopen(request, timeout=timeout) as response:
        return response.read(limit)


def datastore_endpoint(endpoint):
    return endpoint.replace("package_search", "datastore_search")


def category_for(title, tags):
    text = (title + " " + " ".join(tags)).lower()
    for category, terms in TERMS.items():
        if any(term in text for term in terms):
            return category
    return "intelligence"


def normalized_field(value):
    return re.sub(r"\s+", " ", value.strip().lstrip("\ufeff").lower())


def resource_kind(resource):
    fmt = str(resource.get("format") or "").lower().strip()
    url = str(resource.get("url") or "")
    path = urllib.parse.urlsplit(url).path.lower()
    combined = f"{fmt} {path}"
    is_kml = fmt in ("kml", "application/vnd.google-earth.kml+xml") or path.endswith(".kml")
    is_kmz = fmt in ("kmz", "application/vnd.google-earth.kmz") or path.endswith(".kmz")
    if not url or any(word in combined for word in ("arcgis", "wms", "wmts", "shapefile", "shp")):
        return None
    if is_kml:
        return "kml"
    if is_kmz:
        return "kmz"
    if "zip" in combined or path.endswith(".zip"):
        return "zip"
    if "geojson" in combined or path.endswith(".geojson"):
        return "geojson"
    if "wfs" in combined or "service=wfs" in url.lower() or path.endswith("/wfs") or path.endswith("/wfsserver"):
        return "wfs"
    if fmt in ("csv", "text/csv", "csv file") or path.endswith(".csv"):
        return "csv-datastore" if resource.get("datastore_active") else "csv"
    if "json" in combined or path.endswith(".json"):
        return "json"
    if resource.get("datastore_active") and fmt in ("xls", "xlsx", "tsv", "ods", "text", ""):
        return "csv-datastore"
    return None


def package_candidates(portal, endpoint, term, rows=100):
    try:
        payload = fetch_json(endpoint, {
            "q": term,
            "rows": rows,
            "sort": "score desc, metadata_modified desc",
        }, timeout=10)
    except Exception:
        return []
    output = []
    for package in payload.get("result", {}).get("results", []):
        resources = package.get("resources") or []
        ranked = []
        for resource in resources:
            kind = resource_kind(resource)
            if not kind:
                continue
            priority = {"csv-datastore": 0, "geojson": 1, "wfs": 2, "csv": 3, "json": 4, "kml": 5, "kmz": 6, "zip": 7}[kind]
            ranked.append((priority, resource, kind))
        if not ranked:
            continue
        ranked.sort(key=lambda row: row[0])
        tags = [tag.get("name", "") for tag in package.get("tags", []) if isinstance(tag, dict)]
        title = localized(package.get("title") or package.get("name"), "CKAN geospatial resource")
        notes = localized(package.get("notes"), "CKAN-catalogued geospatial resource.")
        homepage = localized(package.get("url"))
        for _, resource, kind in ranked[:2]:
            output.append({
                "portal": portal,
                "endpoint": endpoint,
                "packageName": package.get("name") or package.get("id") or title,
                "title": title,
                "notes": re.sub(r"<[^>]+>", " ", str(notes)),
                "license": localized(package.get("license_title") or package.get("license_id"), "see upstream terms"),
                "tags": tags,
                "category": category_for(title, tags),
                "resourceId": resource.get("id") or "",
                "resourceName": localized(resource.get("name"), title),
                "resourceUrl": resource.get("url") or "",
                "formatKind": kind,
                "homepage": homepage,
                "modified": resource.get("last_modified") or resource.get("created") or package.get("metadata_modified") or "",
            })
    return output


def nested_coordinate(value, depth=0):
    if depth > 4:
        return None
    if isinstance(value, dict):
        lower = {str(k).lower(): v for k, v in value.items()}
        lat = lon = None
        for key in LAT_NAMES:
            if key in lower:
                try:
                    lat = float(lower[key])
                    break
                except (TypeError, ValueError):
                    pass
        for key in LON_NAMES:
            if key in lower:
                try:
                    lon = float(lower[key])
                    break
                except (TypeError, ValueError):
                    pass
        if lat is not None and lon is not None and -90 <= lat <= 90 and -180 <= lon <= 180:
            return lat, lon
        for key in ("location", "geometry", "point", "coordinates", "position", "geolocation"):
            if key in lower:
                found = nested_coordinate(lower[key], depth + 1)
                if found:
                    return found
        for nested in lower.values():
            if isinstance(nested, (dict, list, tuple)):
                found = nested_coordinate(nested, depth + 1)
                if found:
                    return found
    elif isinstance(value, (list, tuple)):
        for item in value[:20]:
            if isinstance(item, (dict, list, tuple)):
                found = nested_coordinate(item, depth + 1)
                if found:
                    return found
        flattened = []
        def walk(item):
            if isinstance(item, (int, float)):
                flattened.append(float(item))
            elif isinstance(item, (list, tuple)):
                for child in item:
                    walk(child)
        walk(value)
        for index in range(0, max(0, len(flattened) - 1), 2):
            lon, lat = flattened[index], flattened[index + 1]
            if -90 <= lat <= 90 and -180 <= lon <= 180:
                return lat, lon
    return None


@functools.lru_cache(maxsize=512)
def wfs_feature_types(base_url):
    query = urllib.parse.urlencode({
        "service": "WFS",
        "request": "GetCapabilities",
    })
    try:
        raw = fetch_bytes(base_url + ("&" if "?" in base_url else "?") + query, limit=8 * 1024 * 1024, timeout=25)
        root = ET.fromstring(raw)
    except Exception:
        return ()
    names = []
    for feature_type in root.iter():
        if not feature_type.tag.endswith("FeatureType"):
            continue
        name = None
        title = None
        for child in feature_type:
            if child.tag.endswith("Name") and child.text:
                name = child.text.strip()
            elif child.tag.endswith("Title") and child.text:
                title = child.text.strip()
        if name:
            names.append((name, title or name))
    return tuple(names)


def choose_wfs_type(types, title, resource_name):
    if not types:
        return None
    text = re.sub(r"[^a-z0-9]+", " ", f"{title} {resource_name}".lower())
    tokens = {token for token in text.split() if len(token) > 3}
    def score(item):
        name, label = item
        haystack = re.sub(r"[^a-z0-9]+", " ", f"{name} {label}".lower())
        return sum(1 for token in tokens if token in haystack)
    return max(types, key=score)[0]


def validate_wfs(candidate):
    parsed = urllib.parse.urlsplit(candidate["resourceUrl"])
    params = urllib.parse.parse_qs(parsed.query)
    base_url = urllib.parse.urlunsplit((parsed.scheme, parsed.netloc, parsed.path, "", ""))
    type_name = None
    for key in ("typeNames", "typeName", "typename", "type"):
        if params.get(key):
            type_name = params[key][0]
            break
    if not type_name:
        type_name = choose_wfs_type(
            wfs_feature_types(base_url),
            candidate["title"],
            candidate["resourceName"],
        )
    if not type_name:
        return None
    attempts = (
        ("2.0.0", "typeNames", "count"),
        ("1.1.0", "typeName", "maxFeatures"),
    )
    output_formats = ("application/json", "json")
    for version, type_key, count_key in attempts:
        for output_format in output_formats:
            query = {
                "service": "WFS",
                "version": version,
                "request": "GetFeature",
                type_key: type_name,
                "outputFormat": output_format,
                "srsName": "EPSG:4326",
                count_key: 3,
            }
            sample_url = base_url + "?" + urllib.parse.urlencode(query)
            try:
                text = fetch_bytes(sample_url, limit=256 * 1024, timeout=18).decode("utf-8", "ignore")
            except Exception:
                continue
            try:
                payload = json.loads(text)
            except Exception:
                continue
            features = payload.get("features")
            if not isinstance(features, list) or not features:
                continue
            if not any(nested_coordinate(feature) for feature in features[:3]):
                continue
            geometry_types = {
                str(feature.get("geometry", {}).get("type") or "")
                for feature in features[:3]
                if isinstance(feature, dict)
            }
            if geometry_types and geometry_types <= {"Point", "MultiPoint"}:
                feature_limit = 500
            elif geometry_types & {"Polygon", "MultiPolygon"}:
                feature_limit = 25
            elif geometry_types & {"LineString", "MultiLineString"}:
                feature_limit = 100
            else:
                feature_limit = 50
            final_query = dict(query)
            final_query[count_key] = feature_limit
            candidate = dict(candidate)
            candidate["adapter"] = "geojson"
            candidate["sourceUrl"] = base_url + "?" + urllib.parse.urlencode(final_query)
            candidate["wfsTypeName"] = type_name
            candidate["wfsVersion"] = version
            candidate["maxEntities"] = feature_limit
            return candidate
    return None


def validate_datastore(candidate):
    endpoint = datastore_endpoint(candidate["endpoint"])
    try:
        payload = fetch_json(endpoint, {"resource_id": candidate["resourceId"], "limit": 3}, timeout=18)
    except Exception:
        return None
    records = payload.get("result", {}).get("records")
    if not isinstance(records, list) or not records:
        return None
    if not any(nested_coordinate(row) for row in records[:3]):
        return None
    candidate = dict(candidate)
    candidate["adapter"] = "json"
    candidate["sourceUrl"] = endpoint + "?" + urllib.parse.urlencode({
        "resource_id": candidate["resourceId"],
        "limit": 5000,
    })
    return candidate


def validate_geojson(candidate, raw=None):
    try:
        if raw is None:
            raw = fetch_bytes(candidate["resourceUrl"], timeout=20)
        text = raw.decode("utf-8", "ignore")
    except Exception:
        return None
    if not re.search(r'"type"\s*:\s*"Feature', text) or '"coordinates"' not in text:
        return None
    for match in re.finditer(r"(-?\d+(?:\.\d+)?)\s*,\s*(-?\d+(?:\.\d+)?)", text[:200000]):
        lon, lat = float(match.group(1)), float(match.group(2))
        if -90 <= lat <= 90 and -180 <= lon <= 180:
            candidate = dict(candidate)
            candidate["adapter"] = "geojson"
            candidate["sourceUrl"] = candidate["resourceUrl"]
            return candidate
    return None


def choose_header(headers, names):
    normalized = {normalized_field(header): header for header in headers}
    for name in names:
        if name in normalized:
            return normalized[name]
    return None


def validate_csv(candidate, raw=None):
    try:
        if raw is None:
            raw = fetch_bytes(candidate["resourceUrl"], timeout=20)
    except Exception:
        return None
    text = raw.decode("utf-8-sig", "ignore")
    try:
        first_line = text.splitlines()[0] if text.splitlines() else ""
        delimiter = ";" if first_line.count(";") > first_line.count(",") else "\t" if first_line.count("\t") > first_line.count(",") else ","
        reader = csv.reader(io.StringIO(text), delimiter=delimiter)
        headers = next(reader)
    except Exception:
        return None
    lat_header = choose_header(headers, LAT_NAMES)
    lon_header = choose_header(headers, LON_NAMES)
    if not lat_header or not lon_header:
        return None
    lat_index = headers.index(lat_header)
    lon_index = headers.index(lon_header)
    valid = False
    for row in reader:
        if len(row) <= max(lat_index, lon_index):
            continue
        try:
            lat = float(row[lat_index].strip())
            lon = float(row[lon_index].strip())
        except (TypeError, ValueError):
            continue
        if -90 <= lat <= 90 and -180 <= lon <= 180:
            valid = True
            break
    if not valid:
        return None
    candidate = dict(candidate)
    candidate["adapter"] = "csv"
    candidate["sourceUrl"] = candidate["resourceUrl"]
    candidate["csvMapping"] = {
        "id": choose_header(headers, ID_NAMES) or "id",
        "latitude": lat_header,
        "longitude": lon_header,
    }
    label = choose_header(headers, LABEL_NAMES)
    timestamp = choose_header(headers, TIME_NAMES)
    if label:
        candidate["csvMapping"]["label"] = label
    if timestamp:
        candidate["csvMapping"]["timestamp"] = timestamp
    return candidate


def extract_kml_text(raw):
    if raw.startswith(b"PK\x03\x04"):
        try:
            with zipfile.ZipFile(io.BytesIO(raw)) as archive:
                for name in archive.namelist():
                    if name.lower().endswith(".kml"):
                        raw = archive.read(name)
                        break
                else:
                    return None
        except Exception:
            return None
    try:
        return raw.decode("utf-8-sig", "ignore")
    except Exception:
        return None


def validate_kml(candidate, depth=0):
    try:
        limit = 12 * 1024 * 1024 if candidate["formatKind"] == "kmz" else 512 * 1024
        raw = fetch_bytes(candidate["resourceUrl"], limit=limit, timeout=25)
    except Exception:
        return None
    text = extract_kml_text(raw)
    if not text:
        return None
    normalized = text.replace("<kml:", "<").replace("</kml:", "</")
    if "<Placemark" not in normalized or "<coordinates" not in normalized:
        href_match = re.search(r"<href[^>]*>\s*([^<\s]+)", normalized, flags=re.I)
        if href_match and "<NetworkLink" in normalized and depth < 2:
            nested = dict(candidate)
            nested["resourceUrl"] = urllib.parse.urljoin(
                candidate["resourceUrl"],
                html.unescape(href_match.group(1)),
            )
            nested["formatKind"] = "kmz" if nested["resourceUrl"].lower().endswith(".kmz") else "kml"
            return validate_kml(nested, depth + 1)
        return None
    coordinate_match = re.search(
        r"<coordinates[^>]*>\s*(-?\d+(?:\.\d+)?)\s*,\s*(-?\d+(?:\.\d+)?)",
        normalized,
        flags=re.I,
    )
    if not coordinate_match:
        return None
    lon, lat = float(coordinate_match.group(1)), float(coordinate_match.group(2))
    if not (-90 <= lat <= 90 and -180 <= lon <= 180):
        return None
    candidate = dict(candidate)
    candidate["adapter"] = candidate["formatKind"]
    candidate["sourceUrl"] = candidate["resourceUrl"]
    return candidate


def validate_json(candidate, raw=None):
    try:
        if raw is None:
            raw = fetch_bytes(candidate["resourceUrl"], timeout=20)
        payload = json.loads(raw.decode("utf-8", "ignore"))
    except Exception:
        return None
    if not nested_coordinate(payload):
        return None
    candidate = dict(candidate)
    candidate["adapter"] = "json"
    candidate["sourceUrl"] = candidate["resourceUrl"]
    return candidate


def validate_zip(candidate):
    try:
        raw = fetch_bytes(candidate["resourceUrl"], limit=12 * 1024 * 1024, timeout=25)
        if not raw.startswith(b"PK\x03\x04"):
            return None
        with zipfile.ZipFile(io.BytesIO(raw)) as archive:
            infos = [info for info in archive.infolist() if info.file_size <= 64 * 1024 * 1024]
            for suffix in (".csv", ".tsv", ".txt"):
                for info in infos:
                    if info.filename.lower().endswith(suffix):
                        return validate_csv(candidate, archive.read(info))
            for suffix in (".geojson", ".json"):
                for info in infos:
                    if info.filename.lower().endswith(suffix):
                        contents = archive.read(info)
                        if suffix == ".geojson" or b'"type"' in contents[:4096] and b"Feature" in contents[:8192]:
                            return validate_geojson(candidate, contents)
                        return validate_json(candidate, contents)
    except Exception:
        return None
    return None


def validate(candidate):
    if candidate["formatKind"] == "csv-datastore":
        return validate_datastore(candidate)
    if candidate["formatKind"] == "geojson":
        return validate_geojson(candidate)
    if candidate["formatKind"] == "wfs":
        return validate_wfs(candidate)
    if candidate["formatKind"] == "csv":
        return validate_csv(candidate)
    if candidate["formatKind"] in ("kml", "kmz"):
        return validate_kml(candidate)
    if candidate["formatKind"] == "zip":
        return validate_zip(candidate)
    return validate_json(candidate)


def manifest_for(candidate):
    digest = hashlib.sha1(f"{candidate['portal']}:{candidate['packageName']}:{candidate['resourceId'] or candidate['resourceUrl']}".encode()).hexdigest()[:10]
    portal_slug = slugify(candidate["portal"], 24).replace("-", "")
    plugin_id = f"ckan-open.{portal_slug}.{digest}"
    adapter = candidate["adapter"]
    poll_ms = 3600000 if re.search(r"incident|traffic|emergency|sensor|outage", candidate["title"], re.I) else 86400000
    manifest = {
        "id": plugin_id,
        "name": f"{candidate['title']}: {candidate['resourceName']}"[:120],
        "version": "0.1.0",
        "description": re.sub(r"\s+", " ", candidate["notes"])[:800],
        "type": "data-layer",
        "format": "declarative",
        "trust": "unverified",
        "capabilities": ["data:own", "network:fetch"],
        "category": candidate["category"],
        "dataSource": {
            "url": candidate["sourceUrl"],
            "method": "GET",
            "pollInterval": poll_ms,
            "format": adapter,
        },
        "rendering": {
            "entityType": "point",
            "color": COLORS.get(candidate["category"], "#22d3ee"),
            "clusterEnabled": True,
            "clusterDistance": 48,
            "maxEntities": candidate.get("maxEntities", 5000),
        },
        "mcpCapabilities": ["point-layer", candidate["category"], "ckan-open-data", f"ckan-{adapter}"],
        "x-wwv-source": {
            "packageVersion": 1,
            "upstreamType": "ckan-open-resource",
            "portal": candidate["portal"],
            "ckanPackage": candidate["packageName"],
            "resourceId": candidate["resourceId"],
            "resourceName": candidate["resourceName"],
            "resourceUrl": candidate["resourceUrl"],
            "formatKind": candidate["formatKind"],
            "license": candidate["license"],
            "homepage": candidate["homepage"] or candidate["resourceUrl"],
            "modified": candidate["modified"],
            "updateStrategy": "poll",
            "generatedBy": "tools/harvest_ckan_open_sources.py",
        },
    }
    if candidate.get("csvMapping"):
        manifest["fieldMapping"] = candidate["csvMapping"]
    return manifest, digest


def write_package(candidate):
    manifest, digest = manifest_for(candidate)
    dirname = slugify(f"{candidate['title']}-{candidate['resourceName']}", limit=54) + "-" + digest
    directory = OUT / dirname
    directory.mkdir(parents=True, exist_ok=True)
    (directory / "plugin.json").write_text(json.dumps(manifest, indent=2, sort_keys=True) + "\n")
    (directory / "README.md").write_text(f"""# {manifest['name']}

WorldWideView data-source package generated from a CKAN open-data resource.

- Plugin ID: `{manifest['id']}`
- Portal: `{candidate['portal']}`
- CKAN package: `{candidate['packageName']}`
- Resource: `{candidate['resourceName']}`
- Source: {manifest['x-wwv-source']['homepage']}
- Adapter: `{candidate['adapter']}` ({candidate['formatKind']})
- License/terms: {candidate['license']}

This package is repo-ready: copy it into a private repository and mount or vendor it beneath a directory listed in `WWV_DATA_SOURCE_DIRS`.
""")
    return {
        "id": manifest["id"], "name": manifest["name"], "category": candidate["category"],
        "path": str(directory.relative_to(ROOT)), "portal": candidate["portal"],
        "package": candidate["packageName"], "resourceId": candidate["resourceId"],
        "adapter": candidate["adapter"], "formatKind": candidate["formatKind"],
    }, dirname


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--target", type=int, default=1000)
    parser.add_argument("--workers", type=int, default=32)
    parser.add_argument("--prune-stale", action="store_true")
    args = parser.parse_args()

    flat_terms = [term for terms in TERMS.values() for term in terms]
    queries = [
        (portal, endpoint, flat_terms[index])
        for index in range(len(flat_terms))
        for portal, endpoint in PORTALS.items()
    ]

    hdx_slot = threading.BoundedSemaphore(1)

    def discovery_candidates(portal, endpoint, term):
        if portal != "hdx":
            return package_candidates(portal, endpoint, term)
        with hdx_slot:
            rows = package_candidates(portal, endpoint, term)
            time.sleep(0.15)
            return rows

    candidates = []
    portal_counts = {portal: 0 for portal in PORTALS}
    with concurrent.futures.ThreadPoolExecutor(max_workers=min(64, len(queries))) as executor:
        futures = {
            executor.submit(discovery_candidates, portal, endpoint, term): portal
            for portal, endpoint, term in queries
        }
        for future in concurrent.futures.as_completed(futures):
            portal = futures[future]
            try:
                rows = future.result()
            except Exception:
                rows = []
            portal_counts[portal] += len(rows)
            candidates.extend(rows)
    for portal, count in portal_counts.items():
        print(f"{portal}: {count} resource candidates", flush=True)

    deduped = []
    seen = set()
    for row in candidates:
        key = row["resourceId"] or row["resourceUrl"]
        if key and key not in seen:
            seen.add(key)
            deduped.append(row)
    print(f"discovered {len(deduped)} unique resource candidates", flush=True)

    by_portal = {portal: [] for portal in PORTALS}
    for row in deduped:
        by_portal.setdefault(row["portal"], []).append(row)
    pool = []
    pool_limit = max(args.target * 5, args.target + 50)
    while len(pool) < pool_limit and any(by_portal.values()):
        for portal in sorted(by_portal):
            if by_portal[portal]:
                pool.append(by_portal[portal].pop(0))
                if len(pool) >= pool_limit:
                    break

    valid = []
    chunk_size = max(args.workers * 8, 64)
    with concurrent.futures.ThreadPoolExecutor(max_workers=args.workers) as executor:
        for start in range(0, len(pool), chunk_size):
            futures = {
                executor.submit(validate, row): row
                for row in pool[start:start + chunk_size]
            }
            for future in concurrent.futures.as_completed(futures):
                try:
                    result = future.result()
                except Exception:
                    result = None
                if result:
                    valid.append(result)
            if len(valid) >= args.target:
                break

    OUT.mkdir(parents=True, exist_ok=True)
    entries = []
    dirs = set()
    for row in valid[: args.target]:
        entry, dirname = write_package(row)
        entries.append(entry)
        dirs.add(dirname)
    if args.prune_stale:
        for child in OUT.iterdir() if OUT.exists() else []:
            if child.is_dir() and child.name not in dirs:
                for file in child.iterdir():
                    file.unlink()
                child.rmdir()

    entries = []
    for path in sorted(OUT.glob("*/plugin.json")):
        try:
            manifest = json.loads(path.read_text())
        except Exception:
            continue
        meta = manifest.get("x-wwv-source", {})
        entries.append({
            "id": manifest["id"], "name": manifest["name"], "category": manifest["category"],
            "path": str(path.parent.relative_to(ROOT)), "portal": meta.get("portal"),
            "package": meta.get("ckanPackage"), "resourceId": meta.get("resourceId"),
            "adapter": manifest.get("dataSource", {}).get("format"),
            "formatKind": meta.get("formatKind"),
        })

    index = {
        "schema": "wwv-data-source-index/v1",
        "count": len(entries),
        "target": args.target,
        "packages": entries,
    }
    (OUT / "index.json").write_text(json.dumps(index, indent=2, sort_keys=True) + "\n")
    stats = {
        "candidateResources": len(deduped),
        "validatedResources": len(valid),
        "packages": len(entries),
        "target": args.target,
        "portals": {portal: sum(1 for entry in entries if entry.get("portal") == portal) for portal in PORTALS},
        "adapters": {adapter: sum(1 for entry in entries if entry.get("adapter") == adapter) for adapter in ("json", "geojson", "csv", "kml", "kmz")},
        "formatKinds": {kind: sum(1 for entry in entries if entry.get("formatKind") == kind) for kind in ("csv-datastore", "geojson", "wfs", "csv", "json", "kml", "kmz", "zip")},
        "generatedAtUnix": int(time.time()),
    }
    (OUT / "harvest-stats.json").write_text(json.dumps(stats, indent=2, sort_keys=True) + "\n")
    print(json.dumps(stats, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()
