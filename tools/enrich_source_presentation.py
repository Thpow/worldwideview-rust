#!/usr/bin/env python3
"""Normalize display names and assign semantic visualizations to source packages."""
import argparse
import hashlib
import json
import re
import sys
import unicodedata
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_ROOT = ROOT / "data-sources"
ICON_BASE = "/icons/semantic"

COLORS = {
    "aviation": "#38bdf8", "civic": "#a78bfa", "communications": "#34d399",
    "conflict": "#f87171", "economic": "#facc15", "education": "#fbbf24",
    "energy": "#fb923c", "environment": "#4ade80", "generic": "#22d3ee",
    "hazard": "#f97316", "health": "#fb7185", "infrastructure": "#eab308",
    "marine": "#0ea5e9", "recreation": "#84cc16", "space": "#c084fc",
    "transport": "#fbbf24", "water": "#06b6d4",
}

RULES = [
    ("aviation", ["airport", "airfield", "aviation", "flight", "airspace", "runway", "heliport", "airstrip", "aircraft", "aerodrome", "aéroport", "aeropuerto", "flughafen", "flygplats", "luchthaven", "uas", "drone"]),
    ("space", ["satellite", "satellites", "satellite imagery", "spacecraft", "space launch", "spaceport", "rocket", "observatory", "iss", "space weather", "orbital", "satélite", "weltraum"]),
    ("health", ["hospital", "hospitals", "clinic", "clinics", "health", "medical", "disease", "covid", "vaccin", "pharmacy", "vaccine", "vaccination", "smitte", "farmacie", "farmacias", "pharmacie", "ambulance", "mosquito", "vector control", "santé", "hôpital", "hopital", "clinique", "salud", "gesundheit", "krankenhaus"]),
    ("education", ["school", "schools", "education", "library", "libraries", "bibliothèque", "bibliothèques", "college", "university", "campus", "école", "escuela", "schule", "skole", "université", "universidad"]),
    ("conflict", ["crime", "police", "policía", "polizei", "gendarmerie", "conflict", "terror", "shooting", "violence", "security incident", "military", "border incident", "prison", "robbery", "law enforcement"]),
    ("hazard", ["wildfire", "wildland fire", "bushfire", "fire", "fire perimeter", "fire detection", "hotspot", "hotspots", "heat detection", "earthquake", "volcano", "tsunami", "hurricane", "cyclone", "typhoon", "tornado", "landslide", "avalanche", "disaster", "emergency", "evacuation", "hazard", "severe weather", "storm report", "storm warning", "smoke", "drought", "incident", "incendie", "feu", "séisme", "erdbeben", "terremoto", "eruption", "éruption", "evacuación"]),
    ("marine", ["ocean", "océan", "marine", "maritime", "shipping", "vessel", "port", "harbor", "harbour", "puerto", "hafen", "havn", "tide", "buoy", "coastal", "côte", "lighthouse", "shellfish", "fisher", "fisheries", "fishing", "pêche", "boat", "marina"]),
    ("water", ["water", "watermain", "stormwater", "wastewater", "sewer", "pump station", "flood", "river", "stream", "streamflow", "lake", "rainfall", "precipitation", "precipitations", "watershed", "wetland", "groundwater", "hydrolog", "gage", "gauge", "dam", "drainage", "manhole", "inlet", "outfall", "cso", "ammonia", "waterway", "eau", "rivière", "inondation", "agua", "río", "lago", "wasser", "fluss", "vann", "elv"]),
    ("communications", ["broadband", "internet", "data center", "datacenter", "fiber", "fibre", "fibra", "cell tower", "wireless", "mobile", "cellular", "2g", "3g", "4g", "5g", "telecom", "télécom", "communication", "peeringdb", "ripe atlas"]),
    ("energy", ["power plant", "electric", "électrique", "electricidad", "energy", "énergie", "energía", "energie", "petroleum", "gasoline", "distillate", "diesel", "refinery", "substation", "transmission", "pipeline", "oil", "gas", "pétrole", "utility", "nuclear", "solar", "wind farm", "éolien", "mine", "mineral", "charging station", "fuel"]),
    ("transport", ["road", "traffic", "trafic", "tráfico", "traveler", "traveller", "511", "transport", "transit", "bridge", "tunnel", "rail", "railroad", "railway", "bus", "metro", "métro", "parking", "park and ride", "stationnement", "commuter", "bike", "cycle", "vélo", "vehicle", "véhicule", "véhicules", "gtfs", "route", "street", "rue", "highway", "motorway", "junction", "driveway", "ferry", "intersection", "crash", "collision", "voirie", "straße", "strasse", "carretera"]),
    ("recreation", ["recreation", "trail", "hikingtrail", "scenic", "viewpoint", "sentier", "park", "parc", "parque", "parkland", "jardin", "camping", "campsite", "swimming", "beach", "plage", "playground", "sport", "marathon", "running", "golf"]),
    ("environment", ["agriculture", "crop", "farm", "fauna", "flora", "forest", "forêt", "bosque", "wald", "tree", "trees", "arbre", "arbres", "species", "espèces", "especies", "habitat", "biodiversity", "biodiversité", "ecosystem", "environment", "environnement", "air quality", "ozone", "pm2.5", "pollution", "conservation", "vegetation", "canopy", "soil", "nature", "wildlife", "wilderness", "protected", "agricultural", "snow", "weather", "meteorological", "météorologique", "météorologiques", "climate", "climat"]),
    ("economic", ["economic", "économie", "economía", "business", "market", "markets", "marché", "marchés", "food", "restaurant", "trade", "shopping", "employment", "emploi", "industry", "commerce", "commerces", "financial", "tourism", "touristique", "touristiques", "enterprise", "entreprises", "entreprise", "shop", "shops", "craft", "crafts", "office", "offices"]),
    ("infrastructure", ["building", "buildings", "bâtiment", "bâtiments", "housing", "logement", "construction", "chantier", "chantiers", "facility", "facilities", "infrastructure", "utility structure", "garbage", "trash", "waste", "recycling", "compost", "déchets", "composteurs", "toilet", "toilets", "toilettes", "sanitation", "camera"]),
    ("civic", ["census", "population", "public service", "public services", "urbanisme", "geoportail", "élection", "élections", "vote", "commune", "communes", "département", "cantons", "boundary", "border", "region", "address", "heritage", "monument", "property", "community", "neighborhood", "neighbourhood", "quartier", "conseil", "district", "zoning", "zonage", "plu", "parcel", "administrative", "government", "civic", "election", "polling", "canton", "municipal", "municipality", "municipalities", "municipaux", "ville", "ciudad", "gemeinde", "stadt", "city", "county", "state", "land use", "planning", "town", "postcode", "postal", "code postal", "postleitzahl", "plz"]),
]
CATEGORY_FALLBACK = {
    "aviation": "aviation", "maritime": "marine", "conflict": "conflict", "energy": "energy",
    "natural-disaster": "hazard", "infrastructure": "infrastructure", "space": "space",
    "economic": "economic", "intelligence": "generic", "custom": "generic",
}
ACRONYMS = {
    "act", "actgov", "usa", "us", "usgs", "noaa", "nasa", "fema", "nws", "nsw", "qld", "vic", "wa", "sa", "tas",
    "gis", "gtfs", "covid", "cdc", "atsdr", "svi", "bretsa", "padus", "row", "unesco", "obis", "gbif", "metar", "pirep", "pireps", "ndbc", "eonet", "openaq",
    "ads", "b", "ads-b", "iss", "census", "acs", "huc", "epa", "fcdmc", "dot", "dod", "faa", "noaa", "nps",
}
SMALL_WORDS = {"a", "an", "and", "as", "at", "by", "de", "des", "du", "for", "in", "la", "le", "les", "of", "on", "or", "the", "to"}


def norm_key(value):
    return re.sub(r"[^\w]+", "", value.lower()).replace("_", "")


def split_camel_token(token):
    value = re.sub(r"(?<=[a-z0-9])(?=[A-Z])", " ", token)
    value = re.sub(r"(?<=[A-Z])(?=[A-Z][a-z])", " ", value)
    return value


def split_camel(value):
    # Only split long concatenated technical tokens. Short mixed-case brands
    # such as OpenSky, PeeringDB, iNaturalist, and PIREPs are already names.
    return " ".join(
        split_camel_token(token) if len(re.sub(r"[^A-Za-z0-9]", "", token)) >= 12 else token
        for token in value.split(" ")
    )


def smart_title(value):
    # Normalize isolated shouting tokens even inside otherwise mixed-case names,
    # while keeping known acronyms intact.
    def normalize_upper(match):
        word = match.group(0)
        if len(word) <= 5 or word.lower() in ACRONYMS:
            return word
        return word.capitalize()

    value = re.sub(r"\b[A-Z]{2,}\b", normalize_upper, value)
    letters = [c for c in value if c.isalpha()]
    if not letters:
        return value
    upper_ratio = sum(c.isupper() for c in letters) / len(letters)
    # Preserve mixed-case multilingual names; normalize shouting-case technical names.
    if upper_ratio < 0.78:
        return value
    words = []
    original_words = value.split(" ")
    lowered_words = value.lower().split()
    for index, (original, word) in enumerate(zip(original_words, lowered_words)):
        core = original.strip("()[]{}.,;:–—")
        bare = word.strip("()[]{}.,;:–—")
        if bare in ACRONYMS or re.fullmatch(r"\d+[a-z]*", bare) or (core.isupper() and 2 <= len(core) <= 5):
            replacement = re.sub(re.escape(core), core.upper(), original, count=1, flags=re.I) if core else original.upper()
            words.append(replacement)
        elif bare in SMALL_WORDS and index not in (0, len(lowered_words) - 1):
            words.append(word)
        else:
            words.append(word.capitalize())
    return " ".join(words)


def clean_part(part):
    part = unicodedata.normalize("NFC", part or "")
    # Strip common database/schema qualification and workflow-status noise from
    # imported GIS layer names before humanizing the remaining words.
    part = re.sub(r"\b[\w-]+\.(?:sde|dbo|gdb)\.", " ", part, flags=re.I)
    part = re.sub(r"\b(?:sde|dbo|gdb)\.[\w-]+", " ", part, flags=re.I)
    part = re.sub(r"[_]+", " ", part)
    part = re.sub(r"\b(feature layer|featurelayer|map service|rest service|wfl1|web map)\b", " ", part, flags=re.I)
    part = re.sub(r"\b(tbc|draft|legacy|deprecated|copy|old|gdb|sde|dbo)\b", " ", part, flags=re.I)
    part = re.sub(r"\bv\d+(?:\.\d+)*\b", " ", part, flags=re.I)
    part = split_camel(part)
    part = re.sub(r"\s+", " ", part).strip(" :-–—")
    part = smart_title(part)
    return part.strip()


def meaningful(part):
    return len(norm_key(part)) >= 3 and norm_key(part) not in {"public", "view", "layer", "service", "data"}


def technical_part(raw):
    lowered = raw.lower()
    digit_count = sum(character.isdigit() for character in raw)
    return (
        bool(re.search(r"(?:^|\b)(?:sde|dbo|gdb)(?:\.|\b)", lowered))
        or digit_count >= 8
        or bool(re.search(r"\b(?:final clipped|mosaic fp|baseline)\b", lowered))
    )


def low_quality_name(value):
    normalized = norm_key(value)
    letters = re.sub(r"[^a-z]", "", value.lower())
    vowels = sum(character in "aeiou" for character in letters)
    return (
        not normalized
        or len(normalized) < 3
        or normalized in {"unnamedsource", "untitled", "full", "sites", "other"}
        or bool(re.fullmatch(r"(?:layer|data|map|view)\d*", normalized))
        or (len(letters) <= 5 and vowels == 0)
    )


def description_name_candidate(manifest):
    description = str(manifest.get("description") or "").strip()
    description = re.sub(
        r"^ArcGIS FeatureServer layer '.*?' from '.*?'\.\s*",
        "",
        description,
        flags=re.I,
    )
    phrase = re.search(
        r"\b(?:of|for) the ([A-Z][^.;]{7,80}?)(?:\s+through|\s+in\s+|\s+for\s+|[.;])",
        description,
    )
    if phrase:
        candidate = phrase.group(1)
    else:
        candidate = re.split(r"(?:\.\s+|\n)", description, maxsplit=1)[0]
    candidate = re.sub(r"\s+", " ", candidate).strip(" .:-–—")
    if len(candidate) < 8 or len(candidate) > 96:
        return None
    if re.match(r"(?i)^(this|the)\s+(dataset|data set|layer|map|service)\b", candidate):
        return None
    if low_quality_name(candidate):
        return None
    return candidate


def proper_name(manifest):
    raw = re.sub(r"\s+", " ", str(manifest.get("name") or "Unnamed source")).strip()
    raw_parts = [part.strip() for part in re.split(r"\s*[:|]\s*", raw) if part.strip()]
    parts = [(part, clean_part(part)) for part in raw_parts if clean_part(part)]
    if not parts:
        base = "Unnamed source"
    elif len(parts) == 1:
        base = parts[0][1]
    else:
        first_raw, first = parts[0]
        rest_raw, rest = parts[-1]
        first_key, rest_key = norm_key(first), norm_key(rest)
        if first_key == rest_key or first_key.endswith(rest_key) or rest_key.endswith(first_key):
            base = first if len(first) >= len(rest) else rest
        else:
            first_good = meaningful(first) and not technical_part(first_raw)
            rest_good = meaningful(rest) and not technical_part(rest_raw)
            if first_good and not rest_good:
                base = first
            elif rest_good and not first_good:
                base = rest
            elif meaningful(first) and meaningful(rest):
                base = f"{first} — {rest}"
            else:
                base = first if meaningful(first) else rest
    base = re.sub(r"\s+", " ", base).strip(" :-–—")
    if len(base) > 96:
        base = base[:96].rsplit(" ", 1)[0].rstrip(" :-–—")
    if low_quality_name(base):
        base = description_name_candidate(manifest) or base
    return base or "Unnamed source"


def has_term(text, term):
    term = term.lower()
    escaped = re.escape(term).replace(r"\ ", r"\s+")
    # Treat simple English plurals as the same semantic concept without
    # returning to loose substring matching.
    if term.endswith("y") and not term.endswith(("ay", "ey", "oy", "uy")):
        escaped = escaped[:-1] + "(?:y|ies)"
    elif term.endswith(("s", "x", "z", "ch", "sh")):
        escaped += "(?:es)?"
    else:
        escaped += "s?"
    return re.search(rf"(?<![a-z0-9]){escaped}(?![a-z0-9])", text) is not None


def infer_scores(text):
    text = re.sub(r"(?<=[a-z])(?=[A-Z])", " ", text)
    normalized = re.sub(r"[_/\-]+", " ", text.lower())
    scores = {
        key: sum(1 for word in set(words) if has_term(normalized, word))
        for key, words in RULES
    }
    if "marine corps" in normalized:
        scores["marine"] = 0
    if re.search(r"satellite cit(?:y|ies)", normalized):
        scores["space"] = 0
    if "solar lit" in normalized and scores.get("recreation"):
        scores["energy"] = 0
    if scores.get("recreation") and has_term(normalized, "trail"):
        # A trail layer remains recreation infrastructure even when its proper
        # noun mentions a lake, river, road, or park.
        scores["recreation"] += 0.5
    return scores


def choose_score(scores, minimum_score=1, preferred=None):
    best_score = max(scores.values(), default=0)
    if best_score < minimum_score:
        return None
    tied = [key for key, _words in RULES if scores.get(key) == best_score]
    if preferred in tied:
        return preferred
    return tied[0] if tied else None


def infer_from_text(text, minimum_score=1, preferred=None):
    return choose_score(infer_scores(text), minimum_score, preferred)


def trusted_category_fallback(manifest):
    category = CATEGORY_FALLBACK.get(manifest.get("category"), "generic")
    return category


def infer_visual(manifest):
    source = manifest.get("x-wwv-source", {})
    fallback = CATEGORY_FALLBACK.get(manifest.get("category"), "generic")
    display_name = str(manifest.get("name", ""))
    title_part, separator, display_layer = display_name.partition(" — ")
    layer_name = str(source.get("layerName") or (display_layer if separator else ""))
    dataset_id = str(source.get("datasetId") or "")
    weighted = {}
    for text, weight in ((layer_name, 2.0), (title_part, 1.0), (dataset_id, 0.5)):
        if not text:
            continue
        for key, score in infer_scores(text).items():
            weighted[key] = weighted.get(key, 0) + score * weight
    primary = " ".join(bit for bit in [display_name, layer_name, dataset_id] if bit)
    match = choose_score(weighted, preferred=fallback)
    if match:
        return match
    # Descriptions often mention incidental access methods or unrelated context.
    # Use them only when at least two independent semantic terms agree.
    secondary = str(manifest.get("description", ""))
    match = infer_from_text(secondary, minimum_score=2, preferred=fallback)
    if match:
        return match
    fallback = trusted_category_fallback(manifest)
    if fallback == "generic":
        return fallback
    # Portal-harvest categories are discovery-query labels, not verified
    # classifications. Trust them only when source metadata contains at least
    # one independent term supporting that category.
    if "harvest_" not in source.get("generatedBy", ""):
        return fallback
    combined = infer_scores(f"{primary} {secondary}")
    return fallback if combined.get(fallback, 0) > 0 else "generic"


def context_suffix(manifest):
    source = manifest.get("x-wwv-source", {})
    for key in ("owner", "sourceDomain", "portal", "state"):
        value = source.get(key)
        if value and isinstance(value, str):
            value = clean_part(value.replace("_", " "))
            if meaningful(value):
                return value
    category = manifest.get("category")
    return clean_part(category.replace("-", " ")) if category else "source"


def presentation_for(manifest):
    key = infer_visual(manifest)
    rendering = manifest.setdefault("rendering", {})
    max_entities = rendering.get("maxEntities") or 0
    geometry = str(manifest.get("x-wwv-source", {}).get("geometryType") or "").lower()
    scale = 0.72
    distance = 44
    if max_entities >= 5000:
        scale, distance = 0.48, 60
    elif max_entities >= 2000:
        scale, distance = 0.56, 54
    elif max_entities >= 500:
        scale, distance = 0.64, 48
    if any(kind in geometry for kind in ("polygon", "polyline", "multipoint")):
        scale = max(0.44, scale - 0.06)
        distance += 4
    rendering.update({
        "entityType": "billboard",
        "color": COLORS[key],
        "icon": f"{ICON_BASE}/{key}.png",
        "iconColor": "#ffffff",
        "iconScale": scale,
        "clusterEnabled": bool(rendering.get("clusterEnabled", max_entities >= 300)),
        "clusterDistance": max(int(rendering.get("clusterDistance") or 0), distance),
    })
    if max_entities and "maxEntities" not in rendering:
        rendering["maxEntities"] = max_entities
    return key


def enrich_file(path):
    manifest = json.loads(path.read_text())
    original = json.dumps(manifest, sort_keys=True)
    manifest["name"] = proper_name(manifest)
    presentation_for(manifest)
    if json.dumps(manifest, sort_keys=True) != original:
        path.write_text(json.dumps(manifest, indent=2, sort_keys=True) + "\n")
    return manifest


def update_readme_title(path, manifest):
    readme = path.with_name("README.md")
    if not readme.is_file():
        return
    lines = readme.read_text().splitlines()
    if not lines:
        return
    title = f"# {manifest['name']}"
    if lines[0] == title:
        return
    lines[0] = title
    readme.write_text("\n".join(lines) + "\n")


def plugin_files(root):
    return sorted(path for path in root.rglob("plugin.json") if path.is_file())


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("roots", nargs="*", type=Path, default=[DEFAULT_ROOT])
    args = parser.parse_args()
    roots = [root if root.is_absolute() else ROOT / root for root in args.roots]
    files = [path for root in roots for path in plugin_files(root)]
    if not files:
        print("no plugin manifests found", file=sys.stderr)
        return 1
    manifests = [enrich_file(path) for path in files]
    # Guarantee human-facing uniqueness without changing stable plugin IDs.
    used = {}
    for manifest, path in zip(manifests, files):
        name = manifest["name"]
        key = norm_key(name)
        if key in used and used[key] != manifest["id"]:
            suffix = context_suffix(manifest)
            candidate = f"{name} ({suffix})"
            if norm_key(candidate) in used:
                digest = hashlib.sha1(manifest["id"].encode()).hexdigest()[:6]
                candidate = f"{name} ({digest})"
            manifest["name"] = candidate
            key = norm_key(candidate)
            path.write_text(json.dumps(manifest, indent=2, sort_keys=True) + "\n")
        used[key] = manifest["id"]
    for manifest, path in zip(manifests, files):
        update_readme_title(path, manifest)
    missing_icons = [m["rendering"]["icon"] for m in manifests if not (ROOT / "web" / m["rendering"]["icon"].lstrip("/")).exists()]
    if missing_icons:
        print(f"missing icon assets: {sorted(set(missing_icons))}", file=sys.stderr)
        return 1
    counts = {}
    for manifest in manifests:
        icon = Path(manifest["rendering"]["icon"]).stem
        counts[icon] = counts.get(icon, 0) + 1
    print(f"enriched {len(manifests)} source presentations across {len(counts)} visual types")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
