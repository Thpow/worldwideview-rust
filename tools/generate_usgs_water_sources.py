#!/usr/bin/env python3
"""Generate per-state USGS instantaneous water-data source packages."""
import json
import urllib.parse
from pathlib import Path

from generate_core_sources import manifest, mapping, slugify

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "data-sources" / "generated-usgs-water"

STATES = [
    ("al", "Alabama"), ("ak", "Alaska"), ("az", "Arizona"), ("ar", "Arkansas"),
    ("ca", "California"), ("co", "Colorado"), ("ct", "Connecticut"), ("de", "Delaware"),
    ("fl", "Florida"), ("ga", "Georgia"), ("hi", "Hawaii"), ("id", "Idaho"),
    ("il", "Illinois"), ("in", "Indiana"), ("ia", "Iowa"), ("ks", "Kansas"),
    ("ky", "Kentucky"), ("la", "Louisiana"), ("me", "Maine"), ("md", "Maryland"),
    ("ma", "Massachusetts"), ("mi", "Michigan"), ("mn", "Minnesota"), ("ms", "Mississippi"),
    ("mo", "Missouri"), ("mt", "Montana"), ("ne", "Nebraska"), ("nv", "Nevada"),
    ("nh", "New Hampshire"), ("nj", "New Jersey"), ("nm", "New Mexico"), ("ny", "New York"),
    ("nc", "North Carolina"), ("nd", "North Dakota"), ("oh", "Ohio"), ("ok", "Oklahoma"),
    ("or", "Oregon"), ("pa", "Pennsylvania"), ("ri", "Rhode Island"), ("sc", "South Carolina"),
    ("sd", "South Dakota"), ("tn", "Tennessee"), ("tx", "Texas"), ("ut", "Utah"),
    ("vt", "Vermont"), ("va", "Virginia"), ("wa", "Washington"), ("wv", "West Virginia"),
    ("wi", "Wisconsin"), ("wy", "Wyoming"), ("dc", "District of Columbia"),
    ("pr", "Puerto Rico"), ("vi", "U.S. Virgin Islands"), ("gu", "Guam"),
    ("as", "American Samoa"), ("mp", "Northern Mariana Islands"),
]

PARAMETERS = [
    ("streamflow", "00060", "Streamflow", "#0284c7"),
    ("gage-height", "00065", "Gage Height", "#06b6d4"),
    ("water-temperature", "00010", "Water Temperature", "#f97316"),
]


def source_for(state_code, state_name, slug, code, label, color):
    query = urllib.parse.urlencode({
        "format": "json",
        "stateCd": state_code,
        "siteStatus": "active",
        "parameterCd": code,
    })
    plugin_slug = f"usgs-{slug}-{state_code}"
    result = manifest(
        f"usgs.{slug}.{state_code}",
        f"USGS {label} — {state_name}",
        f"Active USGS instantaneous {label.lower()} monitoring sites in {state_name}, normalized from WaterML JSON.",
        "maritime",
        f"https://waterservices.usgs.gov/nwis/iv/?{query}",
        "json-mapped",
        900000,
        color,
        10000,
        mapping=mapping(
            "sourceInfo.siteCode[0].value",
            "sourceInfo.geoLocation.geogLocation.latitude",
            "sourceInfo.geoLocation.geogLocation.longitude",
            label="sourceInfo.siteName",
            timestamp="values[0].value[0].dateTime",
        ),
        array_path="value.timeSeries",
        homepage="https://waterdata.usgs.gov/nwis",
    )
    result["fieldMapping"]["properties"] = {
        "siteName": "sourceInfo.siteName",
        "siteCode": "sourceInfo.siteCode[0].value",
        "agency": "sourceInfo.siteCode[0].agencyCode",
        "parameterCode": "variable.variableCode[0].value",
        "parameterName": "variable.variableName",
        "unit": "variable.unit.unitCode",
        "value": "values[0].value[0].value",
        "qualifiers": "values[0].value[0].qualifiers",
    }
    result["x-wwv-source"]["generatedBy"] = "tools/generate_usgs_water_sources.py"
    result["x-wwv-source"]["stateCode"] = state_code
    result["x-wwv-source"]["parameterCode"] = code
    return result, plugin_slug


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    entries = []
    current = set()
    for state_code, state_name in STATES:
        for slug, code, label, color in PARAMETERS:
            source, plugin_slug = source_for(state_code, state_name, slug, code, label, color)
            dirname = slugify(plugin_slug)
            current.add(dirname)
            directory = OUT / dirname
            directory.mkdir(parents=True, exist_ok=True)
            (directory / "plugin.json").write_text(json.dumps(source, indent=2, sort_keys=True) + "\n")
            (directory / "README.md").write_text(f"""# {source['name']}

WorldWideView data-source package generated for the USGS instantaneous-values service.

- Plugin ID: `{source['id']}`
- State/territory: `{state_code}`
- Parameter: `{code}`
- Upstream: https://waterdata.usgs.gov/nwis
- Adapter: explicit WaterML JSON mapping (`json-mapped`)

This package is repo-ready. Copy it into a private repository and mount or vendor it beneath a directory listed in `WWV_DATA_SOURCE_DIRS`.
""")
            entries.append({
                "id": source["id"], "name": source["name"], "category": source["category"],
                "path": str(directory.relative_to(ROOT)), "stateCode": state_code, "parameterCode": code,
            })
    for child in OUT.iterdir():
        if child.is_dir() and child.name not in current:
            for file in child.iterdir():
                file.unlink()
            child.rmdir()
    index = {
        "schema": "wwv-source-index/v1",
        "profile": "generated-usgs-water",
        "count": len(entries),
        "sources": entries,
    }
    (OUT / "index.json").write_text(json.dumps(index, indent=2, sort_keys=True) + "\n")
    print(f"wrote {len(entries)} USGS water-data packages")


if __name__ == "__main__":
    main()
