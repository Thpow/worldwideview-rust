#!/usr/bin/env python3
"""Build the embedded news headline gazetteer used for transparent place inference.

The gazetteer uses only Natural Earth populated places, which are public domain.
Country mentions are represented by their capital-city coordinates and marked as
country references rather than pretending to be precise event locations.
"""
import json
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "crates" / "wwv-ingest" / "data" / "news_places.json"
PLACES_URL = "https://d2ad6b4ur7yvpq.cloudfront.net/naturalearth-3.3.0/ne_10m_populated_places_simple.geojson"
CANONICAL_NAMES = {"Kiev": "Kyiv", "Dnipropetrovsk": "Dnipro"}
COUNTRY_ALIASES = {
    "United States of America": ["United States", "United States of America"],
    "Russian Federation": ["Russia", "Russian Federation"],
    "South Korea": ["South Korea", "Korea"],
    "North Korea": ["North Korea"],
    "Czechia": ["Czech Republic", "Czechia"],
    "Ivory Coast": ["Ivory Coast", "Côte d'Ivoire"],
    "Democratic Republic of the Congo": ["Democratic Republic of the Congo", "Congo"],
    "Republic of the Congo": ["Republic of the Congo", "Congo Republic"],
    "United Arab Emirates": ["United Arab Emirates", "UAE"],
    "United Kingdom": ["United Kingdom", "Britain", "Great Britain"],
}


def fetch_json(url):
    with urllib.request.urlopen(url, timeout=30) as response:
        return json.loads(response.read())


def unique(values):
    output = []
    for value in values:
        if value and value not in output:
            output.append(value)
    return output


def main():
    places = []
    natural_earth = fetch_json(PLACES_URL)
    country_features = []
    for feature in natural_earth["features"]:
        props = feature["properties"]
        if props.get("adm0cap"):
            country_features.append(feature)
        if not (
            props["pop_max"] >= 250000
            or props["adm0cap"]
            or props["worldcity"]
            or props["megacity"]
            or props["scalerank"] <= 5
        ):
            continue
        aliases = unique(
            props.get(key)
            for key in ["name", "nameascii", "namealt", "namepar"]
        )
        name = CANONICAL_NAMES.get(props["name"], props["name"])
        if name not in aliases:
            aliases.insert(0, name)
        rank = (
            100 - props["scalerank"] * 5
            + (20 if props["adm0cap"] else 0)
            + (15 if props["megacity"] else 0)
            + (10 if props["worldcity"] else 0)
            + min(props.get("pop_max", 0) / 1_000_000, 20)
        )
        places.append({
            "kind": "city",
            "name": name,
            "aliases": aliases,
            "latitude": props["latitude"],
            "longitude": props["longitude"],
            "country": props.get("adm0name", ""),
            "countryCode": props.get("iso_a2", ""),
            "admin1": props.get("adm1name", ""),
            "population": props.get("pop_max", 0),
            "rank": rank,
        })

    # Country mentions are common in headlines, but country polygons/centroids are
    # outside the point-like entity model. Natural Earth national capitals provide
    # a transparent public-domain proxy point for those references.
    seen_countries = set()
    for feature in country_features:
        props = feature["properties"]
        country = props.get("adm0name") or props.get("sov0name")
        iso_code = props.get("iso_a2", "")
        if not country or country in seen_countries:
            continue
        seen_countries.add(country)
        aliases = COUNTRY_ALIASES.get(country, [country])
        if props.get("sov0name") and props["sov0name"] not in aliases:
            aliases.append(props["sov0name"])
        places.append({
            "kind": "country",
            "name": country,
            "aliases": unique(aliases),
            "latitude": props["latitude"],
            "longitude": props["longitude"],
            "country": country,
            "countryCode": iso_code,
            "population": props.get("pop_max", 0),
            "rank": 12,
        })

    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(json.dumps(places, separators=(",", ":")) + "\n")
    print(f"wrote {len(places)} news gazetteer places")


if __name__ == "__main__":
    main()
