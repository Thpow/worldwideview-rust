#!/usr/bin/env python3
"""Harvest directly usable geospatial distributions from the data.europa.eu catalog."""
import argparse
import concurrent.futures
import hashlib
import json
import re
import time
import urllib.parse
from pathlib import Path

import harvest_ckan_open_sources as ckan

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "data-sources" / "generated-europa"
SEARCH = "https://data.europa.eu/api/hub/search/search"
USER_AGENT = "WorldWideView-Rust/0.1 (+https://github.com/Thpow/worldwideview-rust)"

COLORS = ckan.COLORS


def fetch_json(url, params=None, timeout=20):
    if params:
        url += ("&" if "?" in url else "?") + urllib.parse.urlencode(params)
    request = urllib.request.Request(url, headers={"User-Agent": USER_AGENT, "Accept": "application/json"})
    with urllib.request.urlopen(request, timeout=timeout) as response:
        return json.load(response)


def label(value):
    if isinstance(value, dict):
        for key in ("en", "fr", "de", "it", "es", "nl"):
            if value.get(key):
                return str(value[key])
        for item in value.values():
            if item:
                return str(item)
        return ""
    if isinstance(value, list):
        return label(value[0]) if value else ""
    return "" if value is None else str(value)


CREDENTIAL_PARAMS = re.compile(
    r"^(api[-_]?key|apikey|key|token|access[-_]?token|secret|sig|signature|"
    r"auth|authorization|password|passwd|pwd|private[-_]?key|client[-_]?secret)$",
    re.IGNORECASE,
)


def strip_credential_params(url):
    """Remove credential-looking query params from harvested dataset URLs;
    publishers occasionally embed live api keys in access/download URLs."""
    parts = urllib.parse.urlsplit(url)
    kept = [
        pair
        for pair in urllib.parse.parse_qsl(parts.query, keep_blank_values=True)
        if not CREDENTIAL_PARAMS.match(pair[0])
    ]
    if len(kept) == len(urllib.parse.parse_qsl(parts.query, keep_blank_values=True)):
        return url
    clean = urllib.parse.urlunsplit(
        (parts.scheme, parts.netloc, parts.path, urllib.parse.urlencode(kept), parts.fragment)
    )
    print(f"  stripped credential param from {parts.netloc}{parts.path}")
    return clean


def urls_for(distribution):
    urls = []
    for key in ("download_url", "access_url"):
        value = distribution.get(key)
        if isinstance(value, str):
            urls.append(value)
        elif isinstance(value, list):
            urls.extend(str(item) for item in value if item)
        elif isinstance(value, dict):
            for item in value.values():
                if isinstance(item, str):
                    urls.append(item)
    seen = []
    for url in urls:
        url = strip_credential_params(url)
        if url.startswith(("http://", "https://")) and url not in seen:
            seen.append(url)
    return seen


def format_text(distribution):
    fmt = distribution.get("format") or {}
    if isinstance(fmt, str):
        return fmt
    if not isinstance(fmt, dict):
        return ""
    return " ".join(str(fmt.get(key) or "") for key in ("id", "label", "resource"))


def resource_kind(distribution, url):
    fmt = format_text(distribution).lower()
    path = urllib.parse.urlsplit(url).path.lower()
    combined = f"{fmt} {path}"
    is_kml = "kml" in combined or path.endswith(".kml")
    is_kmz = "kmz" in combined or path.endswith(".kmz")
    if any(word in combined for word in ("arcgis", "wms", "wmts", "shapefile", "shp")):
        return None
    if "zip" in combined and not is_kmz:
        return None
    if is_kml:
        return "kml"
    if is_kmz:
        return "kmz"
    if "geojson" in combined or path.endswith(".geojson"):
        return "geojson"
    if "wfs" in combined or "service=wfs" in url.lower() or path.endswith("/wfs") or path.endswith("/wfsserver"):
        return "wfs"
    if "csv" in combined or path.endswith(".csv"):
        return "csv"
    if "json" in combined or path.endswith(".json"):
        return "json"
    return None


def package_candidates(term, rows=100, pages=3):
    output = []
    datasets = []
    for page in range(1, pages + 1):
        try:
            payload = fetch_json(SEARCH, {
                "q": term,
                "rows": rows,
                "page": page,
            }, timeout=18)
        except Exception:
            continue
        page_datasets = payload.get("result", {}).get("results", [])
        datasets.extend(page_datasets)
        if not page_datasets:
            break
    for dataset in datasets:
        distributions = []
        for distribution in dataset.get("distributions") or []:
            if not isinstance(distribution, dict):
                continue
            for url in urls_for(distribution)[:1]:
                kind = resource_kind(distribution, url)
                if kind:
                    distributions.append(({"csv": 0, "geojson": 1, "wfs": 2, "json": 3, "kml": 4, "kmz": 5}[kind], distribution, url, kind))
        if not distributions:
            continue
        distributions.sort(key=lambda row: row[0])
        title = ckan.localized(dataset.get("title") or dataset.get("identifier") or dataset.get("id"), "European open-data resource")
        notes = ckan.localized(dataset.get("description"), "data.europa.eu catalogued geospatial resource.")
        keywords = [str(item.get("label") or item.get("id") or "") for item in dataset.get("keywords") or [] if isinstance(item, dict)]
        country = (dataset.get("country") or {}).get("id") if isinstance(dataset.get("country"), dict) else ""
        catalog = (dataset.get("catalog") or {}).get("id") if isinstance(dataset.get("catalog"), dict) else ""
        landing = dataset.get("landing_page") or []
        if isinstance(landing, list) and landing:
            homepage = landing[0].get("resource") if isinstance(landing[0], dict) else str(landing[0])
        else:
            homepage = dataset.get("resource") or ""
        for _, distribution, url, kind in distributions[:2]:
            license_value = distribution.get("license") or {}
            license_name = label(license_value.get("label")) or license_value.get("id") or "see upstream terms"
            output.append({
                "portal": "europa",
                "endpoint": SEARCH,
                "packageName": dataset.get("id") or dataset.get("identifier") or title,
                "title": title,
                "notes": re.sub(r"<[^>]+>", " ", notes),
                "license": license_name,
                "tags": keywords,
                "category": ckan.category_for(title, keywords),
                "resourceId": distribution.get("id") or url,
                "resourceName": ckan.localized(distribution.get("title"), title),
                "resourceUrl": url,
                "formatKind": kind,
                "homepage": homepage,
                "modified": distribution.get("modified") or dataset.get("modified") or "",
                "country": country,
                "catalog": catalog,
            })
    return output


def slugify(value, limit=64):
    slug = re.sub(r"[^a-z0-9]+", "-", value.lower()).strip("-")
    return (slug[:limit].strip("-") or "source")


def manifest_for(candidate):
    digest = hashlib.sha1(f"europa:{candidate['packageName']}:{candidate['resourceId']}".encode()).hexdigest()[:10]
    plugin_id = f"europa.{digest}"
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
        "mcpCapabilities": ["point-layer", candidate["category"], "europa-open-data", f"europa-{adapter}"],
        "x-wwv-source": {
            "packageVersion": 1,
            "upstreamType": "europa-open-resource",
            "portal": "europa",
            "country": candidate.get("country", ""),
            "catalog": candidate.get("catalog", ""),
            "datasetId": candidate["packageName"],
            "resourceId": candidate["resourceId"],
            "resourceName": candidate["resourceName"],
            "resourceUrl": candidate["resourceUrl"],
            "formatKind": candidate["formatKind"],
            "license": candidate["license"],
            "homepage": candidate["homepage"] or candidate["resourceUrl"],
            "modified": candidate["modified"],
            "updateStrategy": "poll",
            "generatedBy": "tools/harvest_europa_sources.py",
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

WorldWideView data-source package generated from a data.europa.eu distribution.

- Plugin ID: `{manifest['id']}`
- Dataset: `{candidate['packageName']}`
- Catalog: `{candidate.get('catalog', '')}`
- Country: `{candidate.get('country', '')}`
- Resource: `{candidate['resourceName']}`
- Source: {manifest['x-wwv-source']['homepage']}
- Adapter: `{candidate['adapter']}` ({candidate['formatKind']})
- License/terms: {candidate['license']}

This package is repo-ready: copy it into a private repository and mount or vendor it beneath a directory listed in `WWV_DATA_SOURCE_DIRS`.
""")
    return dirname


def rebuild_index(stats_extra):
    entries = []
    for path in sorted(OUT.glob("*/plugin.json")):
        try:
            manifest = json.loads(path.read_text())
        except Exception:
            continue
        meta = manifest.get("x-wwv-source", {})
        entries.append({
            "id": manifest["id"],
            "name": manifest["name"],
            "category": manifest["category"],
            "path": str(path.parent.relative_to(ROOT)),
            "country": meta.get("country"),
            "catalog": meta.get("catalog"),
            "datasetId": meta.get("datasetId"),
            "resourceId": meta.get("resourceId"),
            "adapter": manifest.get("dataSource", {}).get("format"),
            "formatKind": meta.get("formatKind"),
        })
    (OUT / "index.json").write_text(json.dumps({
        "schema": "wwv-data-source-index/v1",
        "count": len(entries),
        "packages": entries,
    }, indent=2, sort_keys=True) + "\n")
    stats = {
        "packages": len(entries),
        "countries": {country: sum(1 for entry in entries if entry.get("country") == country) for country in sorted({entry.get("country") for entry in entries if entry.get("country")})},
        "catalogs": {catalog: sum(1 for entry in entries if entry.get("catalog") == catalog) for catalog in sorted({entry.get("catalog") for entry in entries if entry.get("catalog")})},
        "adapters": {adapter: sum(1 for entry in entries if entry.get("adapter") == adapter) for adapter in ("json", "geojson", "csv", "kml", "kmz")},
        "formatKinds": {kind: sum(1 for entry in entries if entry.get("formatKind") == kind) for kind in ("geojson", "wfs", "csv", "json", "kml", "kmz")},
        "generatedAtUnix": int(time.time()),
    }
    stats.update(stats_extra)
    stats["packages"] = len(entries)
    (OUT / "harvest-stats.json").write_text(json.dumps(stats, indent=2, sort_keys=True) + "\n")
    return stats


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--target", type=int, default=1000)
    parser.add_argument("--workers", type=int, default=32)
    parser.add_argument("--pages-per-term", type=int, default=3)
    parser.add_argument("--prune-stale", action="store_true")
    args = parser.parse_args()

    terms = [term for values in ckan.TERMS.values() for term in values]
    candidates = []
    with concurrent.futures.ThreadPoolExecutor(max_workers=12) as executor:
        for rows in executor.map(lambda term: package_candidates(term, pages=args.pages_per_term), terms):
            candidates.extend(rows)
    deduped = []
    seen = set()
    for row in candidates:
        key = row["resourceId"] or row["resourceUrl"]
        if key and key not in seen:
            seen.add(key)
            deduped.append(row)
    print(f"discovered {len(deduped)} unique European resource candidates", flush=True)

    existing_urls = set()
    for root in (ROOT / "data-sources").iterdir():
        if not root.is_dir() or root.name == OUT.name:
            continue
        for manifest_path in root.rglob("plugin.json"):
            try:
                existing = json.loads(manifest_path.read_text())
            except Exception:
                continue
            url = existing.get("dataSource", {}).get("url")
            if url:
                existing_urls.add(url)
    before = len(deduped)
    deduped = [row for row in deduped if row["resourceUrl"] not in existing_urls]
    print(f"filtered {before - len(deduped)} exact source-url duplicates", flush=True)

    valid = []
    pool = deduped[: max(args.target * 5, args.target + 50)]
    with concurrent.futures.ThreadPoolExecutor(max_workers=args.workers) as executor:
        futures = {executor.submit(ckan.validate, row): row for row in pool}
        for future in concurrent.futures.as_completed(futures):
            try:
                result = future.result()
            except Exception:
                result = None
            if result:
                valid.append(result)
                if len(valid) >= args.target:
                    for pending in futures:
                        pending.cancel()
                    break

    OUT.mkdir(parents=True, exist_ok=True)
    dirs = set()
    for row in valid[: args.target]:
        dirs.add(write_package(row))
    if args.prune_stale:
        for child in OUT.iterdir() if OUT.exists() else []:
            if child.is_dir() and child.name not in dirs:
                for file in child.iterdir():
                    file.unlink()
                child.rmdir()

    stats = rebuild_index({
        "candidateResources": len(deduped),
        "validatedResources": len(valid),
        "target": args.target,
    })
    print(json.dumps(stats, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()
