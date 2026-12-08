#!/usr/bin/env python3
"""Generate first-party repo-ready data-source package manifests.

Each emitted directory is intentionally self-contained enough to become its own
private git repository: plugin.json is the runtime contract and README.md records
provenance, update behavior, and integration instructions.
"""
import datetime
import json
import os
import re
import urllib.parse
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "data-sources" / "core"


def slugify(value):
    return re.sub(r"[^a-z0-9]+", "-", value.lower()).strip("-")


YAHOO_BROWSER_HEADERS = {
    "User-Agent": "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/131 Safari/537.36",
}


def load_intraday_packages():
    data_path = Path(__file__).resolve().parent / "intraday_packages.json"
    return json.loads(data_path.read_text())


def manifest(id_, name, description, category, url, fmt, poll_ms, color, max_entities,
             mapping=None, headers=None, auth=None, requires=None, array_path=None,
             license_name="public/open data", homepage=None, trust="built-in", cluster_enabled=None):
    data_source = {
        "url": url,
        "method": "GET",
        "pollInterval": poll_ms,
        "format": fmt,
    }
    if fmt.startswith("yahoo") and not headers:
        headers = dict(YAHOO_BROWSER_HEADERS)
    if headers:
        data_source["headers"] = headers
    if auth:
        data_source["auth"] = auth
    if array_path:
        data_source["arrayPath"] = array_path
    result = {
        "id": id_,
        "name": name,
        "version": "0.1.0",
        "description": description,
        "type": "data-layer",
        "format": "declarative",
        "trust": trust,
        "capabilities": ["data:own", "network:fetch"],
        "category": category,
        "dataSource": data_source,
        "rendering": {
            "entityType": "point",
            "color": color,
            "clusterEnabled": True if cluster_enabled is None else cluster_enabled,
            "clusterDistance": 48,
            "maxEntities": max_entities,
        },
        "mcpCapabilities": ["point-layer", category],
        "x-wwv-source": {
            "packageVersion": 1,
            "license": license_name,
            "homepage": homepage or url,
            "updateStrategy": "poll",
            "generatedBy": "tools/generate_core_sources.py",
        },
    }
    if mapping:
        result["fieldMapping"] = mapping
    if requires:
        result["requires"] = {"envVars": requires}
    return result


def eonet_category_source(slug, title, color, keywords, related_layers):
    source=manifest(
        f"earth.nasa-eonet-{slug}", f"NASA EONET {title}",
        f"Open NASA EONET {title.lower()} events with live event locations, timestamps and category-specific natural-hazard market-risk correlation.",
        "natural-disaster",
        f"https://eonet.gsfc.nasa.gov/api/v3/events/geojson?status=open&category={slug}",
        "geojson", 1800000, color, 500, homepage="https://eonet.gsfc.nasa.gov/")
    source["x-wwv-source"].update({
        "theme":"natural-hazard-market-risk", "assetClass":"multi-asset",
        "correlationKeywords":keywords,
        "relatedLayers":related_layers,
    })
    return source


def mapping(id_, lat, lon, label=None, timestamp=None, altitude=None, heading=None, speed=None):
    result = {"id": id_, "latitude": lat, "longitude": lon, "properties": {}}
    if label: result["label"] = label
    if timestamp: result["timestamp"] = timestamp
    if altitude: result["altitude"] = altitude
    if heading: result["heading"] = heading
    if speed: result["speed"] = speed
    return result


SOURCES = [
 manifest("earth.nasa-eonet-events", "NASA EONET Natural Events", "Open natural events tracked by NASA's Earth Observatory Natural Event Tracker.", "natural-disaster", "https://eonet.gsfc.nasa.gov/api/v3/events/geojson?status=open", "geojson", 1800000, "#ef4444", 1000, homepage="https://eonet.gsfc.nasa.gov/"),

    eonet_category_source("wildfires", "Wildfires", "#ef4444", ["wildfire","fire-weather","insurance","agriculture","power"], ["earth.gdacs-alerts","earth.noaa-nws-active-alerts","earth.google-news-climate-commodity-risk"]),
    eonet_category_source("severeStorms", "Severe Storms", "#f97316", ["storms","hurricane","shipping","insurance","energy-demand"], ["earth.gdacs-alerts","earth.noaa-nws-active-alerts","earth.marinelink-shipping-news"]),
    eonet_category_source("volcanoes", "Volcanoes", "#b91c1c", ["volcano","aviation","tourism","supply-chain"], ["earth.smithsonian-volcanic-activity","earth.gdacs-alerts","earth.faa-active-airport-events"]),
    eonet_category_source("floods", "Floods", "#2563eb", ["flood","insurance","agriculture","infrastructure","supply-chain"], ["earth.gdacs-alerts","earth.noaa-nws-active-alerts","earth.google-news-climate-commodity-risk"]),
    eonet_category_source("drought", "Drought", "#a16207", ["drought","agriculture","water","energy","food-inflation"], ["earth.gdacs-alerts","earth.google-news-climate-commodity-risk"]),
    eonet_category_source("landslides", "Landslides", "#78350f", ["landslide","mining","infrastructure","supply-chain"], ["earth.gdacs-alerts","earth.usgs-mrds-mineral-sites"]),
    eonet_category_source("earthquakes", "Earthquakes", "#7f1d1d", ["earthquake","infrastructure","insurance","supply-chain"], ["earth.gdacs-alerts","earth.usgs-m45-earthquakes-week"]),
    eonet_category_source("snow", "Snow and Ice Storms", "#93c5fd", ["snow","energy-demand","transport","agriculture"], ["earth.noaa-nws-active-alerts","earth.gdacs-alerts"]),
    eonet_category_source("tempExtremes", "Temperature Extremes", "#dc2626", ["heat","freeze","energy-demand","crops","labor"], ["earth.noaa-nws-active-alerts","earth.google-news-climate-commodity-risk"]),
    eonet_category_source("seaLakeIce", "Sea and Lake Ice", "#67e8f9", ["sea-ice","shipping","arctic","energy"], ["earth.gdacs-alerts","earth.marinelink-shipping-news"]),
    eonet_category_source("dustHaze", "Dust and Haze", "#d6b656", ["dust","air-quality","aviation","health","solar-generation"], ["earth.gdacs-alerts","earth.noaa-nws-active-alerts"]),
    eonet_category_source("waterColor", "Water Color Events", "#14b8a6", ["algal-bloom","water-quality","fisheries","ports"], ["earth.gdacs-alerts","earth.noaa-nws-active-alerts"]),
    eonet_category_source("manmade", "Manmade Hazards", "#6b7280", ["industrial-accident","infrastructure","supply-chain","insurance"], ["earth.gdacs-alerts","earth.google-news-geopolitical-risk"]),
 manifest("earth.noaa-nws-active-alerts", "NOAA NWS Active Weather Alerts", "Active United States National Weather Service weather, hydrologic, and marine alerts.", "natural-disaster", "https://api.weather.gov/alerts/active?status=actual&message_type=alert", "geojson", 120000, "#f97316", 2000, homepage="https://www.weather.gov/documentation/services-web-api"),
 manifest("earth.gdacs-alerts", "GDACS Global Disaster Alerts", "Global Disaster Alert and Coordination System earthquake, cyclone, flood, volcano, drought, and tsunami alerts.", "natural-disaster", "https://www.gdacs.org/xml/rss.xml", "gdacs-rss", 600000, "#dc2626", 500, homepage="https://www.gdacs.org/"),
 manifest("earth.noaa-aurora-ovation", "NOAA Aurora Ovation", "NOAA SWPC OVATION auroral oval probability/intensity grid sampled as point entities.", "space", "https://services.swpc.noaa.gov/json/ovation_aurora_latest.json", "json", 300000, "#22c55e", 2500, homepage="https://www.swpc.noaa.gov/products/aurora-30-minute-forecast"),
 manifest("earth.noaa-ndbc-buoys", "NOAA NDBC Ocean Buoys", "NOAA National Data Buoy Center active moored buoys, drifting buoys, coastal stations, and DART tsunami stations.", "maritime", "https://www.ndbc.noaa.gov/activestations.xml", "ndbc-xml", 21600000, "#0ea5e9", 2000, homepage="https://www.ndbc.noaa.gov/"),
 manifest("earth.noaa-tide-stations", "NOAA Tide and Water-Level Stations", "NOAA CO-OPS stations with water-level products.", "maritime", "https://api.tidesandcurrents.noaa.gov/mdapi/prod/webapi/stations.json?type=waterlevels", "json", 86400000, "#38bdf8", 1000, homepage="https://tidesandcurrents.noaa.gov/"),
 manifest("earth.opensky-aircraft", "OpenSky Live Aircraft", "Global ADS-B aircraft state vectors from the OpenSky Network anonymous public API.", "aviation", "https://opensky-network.org/api/states/all", "json-mapped", 30000, "#60a5fa", 8000, mapping=mapping("[0]", "[6]", "[5]", label="[1]", timestamp="[3]", altitude="[7]", heading="[10]", speed="[9]"), array_path="states", homepage="https://opensky-network.org/"),
 manifest("earth.adsb-military-aircraft", "ADS-B Military Aircraft", "Military and government aircraft currently visible through the public ADSB.lol aggregator.", "military", "https://api.adsb.lol/v2/mil", "json", 7200000, "#f43f5e", 3000, homepage="https://adsb.lol/"),
 manifest("earth.adsb-ladd-aircraft", "ADS-B LADD Aircraft", "Limited Aircraft Data Display aircraft visible through the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/ladd", "json", 7200000, "#818cf8", 2000, homepage="https://adsb.lol/"),
 manifest("earth.digitraffic-ais-vessels", "Baltic Live Cargo and Vessel AIS", "Live Automatic Identification System vessel positions in Finnish and Baltic waters from Digitraffic, including speed, course, heading, MMSI, and navigation status.", "maritime", "https://meri.digitraffic.fi/api/ais/v1/locations", "geojson", 30000, "#0ea5e9", 1500, homepage="https://www.digitraffic.fi/en/marine-traffic/"),
 manifest("earth.digitraffic-live-trains", "Finland Live Freight and Passenger Trains", "Live train positions across the Finnish rail network from Digitraffic, including train number, speed, timestamp, and GPS accuracy.", "infrastructure", "https://rata.digitraffic.fi/api/v1/train-locations.geojson/latest", "geojson", 30000, "#facc15", 1500, homepage="https://www.digitraffic.fi/en/railway-traffic/"),
 manifest("earth.adsb-memphis-cargo-traffic", "Memphis Air Cargo Hub Traffic", "Live aircraft within 200 nautical miles of the Memphis FedEx superhub from the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/point/35.0424/-89.9767/200", "json-mapped", 7200000, "#22d3ee", 1000, mapping=mapping("hex", "lat", "lon", label="flight", altitude="alt_geom", heading="track", speed="gs"), array_path="ac", homepage="https://adsb.lol/"),
 manifest("earth.adsb-louisville-cargo-traffic", "Louisville Air Cargo Hub Traffic", "Live aircraft within 200 nautical miles of the Louisville UPS Worldport hub from the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/point/38.1742/-85.7360/200", "json-mapped", 7200000, "#22d3ee", 1000, mapping=mapping("hex", "lat", "lon", label="flight", altitude="alt_geom", heading="track", speed="gs"), array_path="ac", homepage="https://adsb.lol/"),
 manifest("earth.adsb-anchorage-cargo-traffic", "Anchorage Transpacific Cargo Traffic", "Live aircraft within 200 nautical miles of Anchorage, a major transpacific freight hub, from the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/point/61.1743/-149.9962/200", "json-mapped", 7200000, "#22d3ee", 1000, mapping=mapping("hex", "lat", "lon", label="flight", altitude="alt_geom", heading="track", speed="gs"), array_path="ac", homepage="https://adsb.lol/"),
 manifest("earth.adsb-frankfurt-cargo-traffic", "Frankfurt Air Cargo Hub Traffic", "Live aircraft within 200 nautical miles of Frankfurt Airport's cargo hub from the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/point/50.0379/8.5622/200", "json-mapped", 7200000, "#22d3ee", 1000, mapping=mapping("hex", "lat", "lon", label="flight", altitude="alt_geom", heading="track", speed="gs"), array_path="ac", homepage="https://adsb.lol/"),
 manifest("earth.adsb-leipzig-dhl-cargo-traffic", "Leipzig DHL Cargo Hub Traffic", "Live aircraft within 200 nautical miles of the Leipzig/Halle DHL hub from the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/point/51.4239/12.2364/200", "json-mapped", 7200000, "#22d3ee", 1000, mapping=mapping("hex", "lat", "lon", label="flight", altitude="alt_geom", heading="track", speed="gs"), array_path="ac", homepage="https://adsb.lol/"),
 manifest("earth.adsb-dubai-cargo-traffic", "Dubai Air Cargo Hub Traffic", "Live aircraft within 200 nautical miles of Dubai's air cargo hub from the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/point/25.2532/55.3657/200", "json-mapped", 7200000, "#22d3ee", 1000, mapping=mapping("hex", "lat", "lon", label="flight", altitude="alt_geom", heading="track", speed="gs"), array_path="ac", homepage="https://adsb.lol/"),
 manifest("earth.adsb-hongkong-cargo-traffic", "Hong Kong Air Cargo Hub Traffic", "Live aircraft within 200 nautical miles of Hong Kong International Airport's cargo hub from the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/point/22.3080/113.9185/200", "json-mapped", 7200000, "#22d3ee", 1000, mapping=mapping("hex", "lat", "lon", label="flight", altitude="alt_geom", heading="track", speed="gs"), array_path="ac", homepage="https://adsb.lol/"),
 manifest("earth.adsb-singapore-cargo-traffic", "Singapore Air Cargo Hub Traffic", "Live aircraft within 200 nautical miles of Singapore Changi's cargo hub from the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/point/1.3644/103.9915/200", "json-mapped", 7200000, "#22d3ee", 1000, mapping=mapping("hex", "lat", "lon", label="flight", altitude="alt_geom", heading="track", speed="gs"), array_path="ac", homepage="https://adsb.lol/"),
 manifest("earth.adsb-chicago-ord-cargo-traffic", "Chicago ORD Air Cargo Traffic", "Live aircraft within 200 nautical miles of Chicago O’Hare air cargo and passenger traffic from the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/point/41.9742/-87.9073/200", "json-mapped", 7200000, "#22d3ee", 1000, mapping=mapping("hex", "lat", "lon", label="flight", altitude="alt_geom", heading="track", speed="gs"), array_path="ac", homepage="https://adsb.lol/"),
 manifest("earth.adsb-losangeles-lax-cargo-traffic", "Los Angeles LAX Air Cargo Traffic", "Live aircraft within 200 nautical miles of Los Angeles International transpacific air cargo traffic from the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/point/33.9416/-118.4085/200", "json-mapped", 7200000, "#22d3ee", 1000, mapping=mapping("hex", "lat", "lon", label="flight", altitude="alt_geom", heading="track", speed="gs"), array_path="ac", homepage="https://adsb.lol/"),
 manifest("earth.adsb-newyork-jfk-cargo-traffic", "New York JFK Air Cargo Traffic", "Live aircraft within 200 nautical miles of New York JFK transatlantic air cargo traffic from the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/point/40.6413/-73.7781/200", "json-mapped", 7200000, "#22d3ee", 1000, mapping=mapping("hex", "lat", "lon", label="flight", altitude="alt_geom", heading="track", speed="gs"), array_path="ac", homepage="https://adsb.lol/"),
 manifest("earth.adsb-miami-cargo-traffic", "Miami Air Cargo Traffic", "Live aircraft within 200 nautical miles of Miami Latin America air cargo traffic from the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/point/25.7959/-80.287/200", "json-mapped", 7200000, "#22d3ee", 1000, mapping=mapping("hex", "lat", "lon", label="flight", altitude="alt_geom", heading="track", speed="gs"), array_path="ac", homepage="https://adsb.lol/"),
 manifest("earth.adsb-atlanta-cargo-traffic", "Atlanta Air Cargo Traffic", "Live aircraft within 200 nautical miles of Atlanta air cargo and logistics traffic from the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/point/33.6407/-84.4277/200", "json-mapped", 7200000, "#22d3ee", 1000, mapping=mapping("hex", "lat", "lon", label="flight", altitude="alt_geom", heading="track", speed="gs"), array_path="ac", homepage="https://adsb.lol/"),
 manifest("earth.adsb-cincinnati-cargo-traffic", "Cincinnati Air Cargo Traffic", "Live aircraft within 200 nautical miles of Cincinnati/Northern Kentucky DHL and Amazon air cargo traffic from the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/point/39.0469/-84.6628/200", "json-mapped", 7200000, "#22d3ee", 1000, mapping=mapping("hex", "lat", "lon", label="flight", altitude="alt_geom", heading="track", speed="gs"), array_path="ac", homepage="https://adsb.lol/"),
 manifest("earth.adsb-ontario-ca-cargo-traffic", "Ontario California Air Cargo Traffic", "Live aircraft within 200 nautical miles of Ontario California e-commerce and transpacific air cargo traffic from the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/point/34.056/-117.6012/200", "json-mapped", 7200000, "#22d3ee", 1000, mapping=mapping("hex", "lat", "lon", label="flight", altitude="alt_geom", heading="track", speed="gs"), array_path="ac", homepage="https://adsb.lol/"),
 manifest("earth.adsb-dallas-dfw-cargo-traffic", "Dallas Fort Worth Air Cargo Traffic", "Live aircraft within 200 nautical miles of Dallas/Fort Worth air cargo and logistics traffic from the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/point/32.8998/-97.0403/200", "json-mapped", 7200000, "#22d3ee", 1000, mapping=mapping("hex", "lat", "lon", label="flight", altitude="alt_geom", heading="track", speed="gs"), array_path="ac", homepage="https://adsb.lol/"),
 manifest("earth.adsb-amsterdam-cargo-traffic", "Amsterdam Air Cargo Traffic", "Live aircraft within 200 nautical miles of Amsterdam Schiphol European air cargo traffic from the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/point/52.3105/4.7683/200", "json-mapped", 7200000, "#22d3ee", 1000, mapping=mapping("hex", "lat", "lon", label="flight", altitude="alt_geom", heading="track", speed="gs"), array_path="ac", homepage="https://adsb.lol/"),
 manifest("earth.adsb-paris-cdg-cargo-traffic", "Paris CDG Air Cargo Traffic", "Live aircraft within 200 nautical miles of Paris Charles de Gaulle European air cargo traffic from the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/point/49.0097/2.5479/200", "json-mapped", 7200000, "#22d3ee", 1000, mapping=mapping("hex", "lat", "lon", label="flight", altitude="alt_geom", heading="track", speed="gs"), array_path="ac", homepage="https://adsb.lol/"),
 manifest("earth.adsb-incheon-cargo-traffic", "Incheon Air Cargo Traffic", "Live aircraft within 200 nautical miles of Incheon Northeast Asia air cargo traffic from the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/point/37.4602/126.4407/200", "json-mapped", 7200000, "#22d3ee", 1000, mapping=mapping("hex", "lat", "lon", label="flight", altitude="alt_geom", heading="track", speed="gs"), array_path="ac", homepage="https://adsb.lol/"),
 manifest("earth.adsb-shanghai-pudong-cargo-traffic", "Shanghai Pudong Air Cargo Traffic", "Live aircraft within 200 nautical miles of Shanghai Pudong China export air cargo traffic from the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/point/31.1443/121.8083/200", "json-mapped", 7200000, "#22d3ee", 1000, mapping=mapping("hex", "lat", "lon", label="flight", altitude="alt_geom", heading="track", speed="gs"), array_path="ac", homepage="https://adsb.lol/"),
 manifest("earth.adsb-tokyo-narita-cargo-traffic", "Tokyo Narita Air Cargo Traffic", "Live aircraft within 200 nautical miles of Tokyo Narita transpacific air cargo traffic from the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/point/35.772/140.3929/200", "json-mapped", 7200000, "#22d3ee", 1000, mapping=mapping("hex", "lat", "lon", label="flight", altitude="alt_geom", heading="track", speed="gs"), array_path="ac", homepage="https://adsb.lol/"),
 manifest("earth.adsb-mexico-city-cargo-traffic", "Mexico City Air Cargo Traffic", "Live aircraft within 200 nautical miles of Mexico City Latin America air cargo traffic from the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/point/19.4363/-99.0721/200", "json-mapped", 7200000, "#22d3ee", 1000, mapping=mapping("hex", "lat", "lon", label="flight", altitude="alt_geom", heading="track", speed="gs"), array_path="ac", homepage="https://adsb.lol/"),
 manifest("earth.adsb-saopaulo-gru-cargo-traffic", "São Paulo GRU Air Cargo Traffic", "Live aircraft within 200 nautical miles of São Paulo South America air cargo traffic from the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/point/-23.4356/-46.4731/200", "json-mapped", 7200000, "#22d3ee", 1000, mapping=mapping("hex", "lat", "lon", label="flight", altitude="alt_geom", heading="track", speed="gs"), array_path="ac", homepage="https://adsb.lol/"),
 manifest("earth.adsb-santiago-cargo-traffic", "Santiago Air Cargo Traffic", "Live aircraft within 200 nautical miles of Santiago Chile South America air cargo traffic from the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/point/-33.393/-70.785/200", "json-mapped", 7200000, "#22d3ee", 1000, mapping=mapping("hex", "lat", "lon", label="flight", altitude="alt_geom", heading="track", speed="gs"), array_path="ac", homepage="https://adsb.lol/"),
 manifest("earth.adsb-johannesburg-cargo-traffic", "Johannesburg Air Cargo Traffic", "Live aircraft within 200 nautical miles of Johannesburg Southern Africa air cargo traffic from the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/point/-26.1367/28.2411/200", "json-mapped", 7200000, "#22d3ee", 1000, mapping=mapping("hex", "lat", "lon", label="flight", altitude="alt_geom", heading="track", speed="gs"), array_path="ac", homepage="https://adsb.lol/"),
 manifest("earth.adsb-lagos-cargo-traffic", "Lagos Air Cargo Traffic", "Live aircraft within 200 nautical miles of Lagos West Africa air cargo traffic from the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/point/6.5774/3.3212/200", "json-mapped", 7200000, "#22d3ee", 1000, mapping=mapping("hex", "lat", "lon", label="flight", altitude="alt_geom", heading="track", speed="gs"), array_path="ac", homepage="https://adsb.lol/"),
 manifest("earth.adsb-nairobi-cargo-traffic", "Nairobi Air Cargo Traffic", "Live aircraft within 200 nautical miles of Nairobi East Africa air cargo traffic from the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/point/-1.3192/36.9278/200", "json-mapped", 7200000, "#22d3ee", 1000, mapping=mapping("hex", "lat", "lon", label="flight", altitude="alt_geom", heading="track", speed="gs"), array_path="ac", homepage="https://adsb.lol/"),
 manifest("earth.adsb-doha-cargo-traffic", "Doha Air Cargo Traffic", "Live aircraft within 200 nautical miles of Doha Gulf and Europe-Asia transfer air cargo traffic from the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/point/25.2731/51.6081/200", "json-mapped", 7200000, "#22d3ee", 1000, mapping=mapping("hex", "lat", "lon", label="flight", altitude="alt_geom", heading="track", speed="gs"), array_path="ac", homepage="https://adsb.lol/"),
 manifest("earth.adsb-riyadh-cargo-traffic", "Riyadh Air Cargo Traffic", "Live aircraft within 200 nautical miles of Riyadh Gulf air cargo traffic from the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/point/24.9576/46.6988/200", "json-mapped", 7200000, "#22d3ee", 1000, mapping=mapping("hex", "lat", "lon", label="flight", altitude="alt_geom", heading="track", speed="gs"), array_path="ac", homepage="https://adsb.lol/"),
 manifest("earth.adsb-mumbai-cargo-traffic", "Mumbai Air Cargo Traffic", "Live aircraft within 200 nautical miles of Mumbai India trade and pharmaceutical air cargo traffic from the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/point/19.0896/72.8656/200", "json-mapped", 7200000, "#22d3ee", 1000, mapping=mapping("hex", "lat", "lon", label="flight", altitude="alt_geom", heading="track", speed="gs"), array_path="ac", homepage="https://adsb.lol/"),
 manifest("earth.adsb-delhi-cargo-traffic", "Delhi Air Cargo Traffic", "Live aircraft within 200 nautical miles of Delhi North India air cargo traffic from the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/point/28.5562/77.1/200", "json-mapped", 7200000, "#22d3ee", 1000, mapping=mapping("hex", "lat", "lon", label="flight", altitude="alt_geom", heading="track", speed="gs"), array_path="ac", homepage="https://adsb.lol/"),
 manifest("earth.adsb-bangkok-cargo-traffic", "Bangkok Air Cargo Traffic", "Live aircraft within 200 nautical miles of Bangkok Southeast Asia air cargo traffic from the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/point/13.69/100.7501/200", "json-mapped", 7200000, "#22d3ee", 1000, mapping=mapping("hex", "lat", "lon", label="flight", altitude="alt_geom", heading="track", speed="gs"), array_path="ac", homepage="https://adsb.lol/"),
 manifest("earth.adsb-kualalumpur-cargo-traffic", "Kuala Lumpur Air Cargo Traffic", "Live aircraft within 200 nautical miles of Kuala Lumpur Southeast Asia air cargo traffic from the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/point/2.7456/101.7099/200", "json-mapped", 7200000, "#22d3ee", 1000, mapping=mapping("hex", "lat", "lon", label="flight", altitude="alt_geom", heading="track", speed="gs"), array_path="ac", homepage="https://adsb.lol/"),
 manifest("earth.adsb-sydney-cargo-traffic", "Sydney Air Cargo Traffic", "Live aircraft within 200 nautical miles of Sydney Oceania air cargo traffic from the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/point/-33.9399/151.1753/200", "json-mapped", 7200000, "#22d3ee", 1000, mapping=mapping("hex", "lat", "lon", label="flight", altitude="alt_geom", heading="track", speed="gs"), array_path="ac", homepage="https://adsb.lol/"),
 manifest("earth.adsb-auckland-cargo-traffic", "Auckland Air Cargo Traffic", "Live aircraft within 200 nautical miles of Auckland New Zealand and South Pacific air cargo traffic from the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/point/-37.0082/174.785/200", "json-mapped", 7200000, "#22d3ee", 1000, mapping=mapping("hex", "lat", "lon", label="flight", altitude="alt_geom", heading="track", speed="gs"), array_path="ac", homepage="https://adsb.lol/"),
 manifest("earth.digitraffic-road-traffic-messages", "Finland Live Road Logistics Disruptions", "Live Finnish road-traffic messages, incidents, restrictions, roadworks, and disruptions from Digitraffic; line geometries are represented by their first coordinate for logistics-risk alerting.", "infrastructure", "https://tie.digitraffic.fi/api/traffic-message/v1/messages", "geojson", 120000, "#f97316", 2000, homepage="https://www.digitraffic.fi/en/road-traffic/"),
 manifest("earth.digitraffic-road-weather-stations", "Finland Road Weather Stations", "Finnish road-weather station locations relevant to freight routing and winter logistics disruption monitoring.", "infrastructure", "https://tie.digitraffic.fi/api/weather/v1/stations", "geojson", 300000, "#38bdf8", 2000, homepage="https://www.digitraffic.fi/en/road-traffic/"),
 manifest("earth.digitraffic-navigation-aid-faults", "Baltic Navigation Aid Faults", "Live and recent faults affecting Baltic aids to navigation, including unlit or otherwise degraded maritime navigation infrastructure.", "maritime", "https://meri.digitraffic.fi/api/aton/v1/faults", "geojson", 300000, "#f97316", 1000, homepage="https://www.digitraffic.fi/en/marine-traffic/"),
 manifest("earth.digitraffic-winter-navigation-points", "Baltic Winter Navigation Ports and Waypoints", "Baltic ports, waypoints, and winter-navigation reference locations used for icebreaker and cold-weather shipping operations.", "maritime", "https://meri.digitraffic.fi/api/winter-navigation/v2/locations", "geojson", 86400000, "#0ea5e9", 2000, homepage="https://www.digitraffic.fi/en/marine-traffic/"),
 manifest("earth.usgs-mrds-mineral-sites", "USGS Global Mineral Resource Sites", "Global mineral resource sites, mines, deposits, prospects, and past producers from the USGS Mineral Resources Data System WFS; commodity-relevant properties include development status, operator, ore commodities, and references.", "economic", "https://mrdata.usgs.gov/services/mrds?service=WFS&version=2.0.0&request=GetFeature&typeNames=ms%3Amrds-high&count=5000&outputFormat=gml3", "gml", 86400000, "#eab308", 5000, homepage="https://mrdata.usgs.gov/"),
 manifest("earth.launch-library-upcoming-launches", "Upcoming Rocket Launches", "Upcoming orbital and suborbital launches with pad coordinates from The Space Devs Launch Library 2.", "space", "https://ll.thespacedevs.com/2.2.0/launch/upcoming/?limit=100&mode=detailed", "json-mapped", 1800000, "#c084fc", 200, mapping=mapping("id", "pad.latitude", "pad.longitude", label="name", timestamp="net"), array_path="results", homepage="https://thespacedevs.com/llapi"),
 manifest("earth.launch-library-pads", "Rocket Launch Pads", "Worldwide orbital and suborbital launch pads from Launch Library 2.", "space", "https://ll.thespacedevs.com/2.2.0/pad/?limit=300", "json-mapped", 86400000, "#a855f7", 300, mapping=mapping("id", "latitude", "longitude", label="name"), array_path="results", homepage="https://thespacedevs.com/llapi"),
 manifest("earth.peeringdb-facilities", "PeeringDB Data Centers", "Public PeeringDB colocation and interconnection facilities with coordinates.", "infrastructure", "https://www.peeringdb.com/api/fac?limit=10000", "json", 21600000, "#facc15", 5000, homepage="https://www.peeringdb.com/"),
 manifest("earth.ripe-atlas-probes", "RIPE Atlas Probes", "Active RIPE Atlas network measurement probes with coordinates.", "cyber", "https://atlas.ripe.net/api/v2/probes/?status=1&page_size=1000", "json", 3600000, "#10b981", 1000, homepage="https://atlas.ripe.net/"),
 manifest("earth.ripe-atlas-anchors", "RIPE Atlas Anchors", "RIPE Atlas network measurement anchors with coordinates.", "cyber", "https://atlas.ripe.net/api/v2/anchors/?page_size=1000", "json", 3600000, "#059669", 1000, homepage="https://atlas.ripe.net/"),
 manifest("earth.ourairports-airports", "OurAirports Airports", "Worldwide airports, heliports, seaplane bases, and airfields from the community-maintained OurAirports dataset.", "aviation", "https://raw.githubusercontent.com/davidmegginson/ourairports-data/main/airports.csv", "csv", 86400000, "#93c5fd", 12000, homepage="https://ourairports.com/data/"),
 manifest("earth.ourairports-navaids", "OurAirports Navaids", "Worldwide aviation navigation aids from OurAirports.", "aviation", "https://raw.githubusercontent.com/davidmegginson/ourairports-data/main/navaids.csv", "csv", 86400000, "#7dd3fc", 5000, homepage="https://ourairports.com/data/"),
 manifest("earth.wri-power-plants", "WRI Global Power Plants", "Global power plants with capacity, fuel, owner, and generation metadata from the World Resources Institute database mirror.", "infrastructure", "https://raw.githubusercontent.com/wri/global-power-plant-database/master/output_database/global_power_plant_database.csv", "csv", 604800000, "#f59e0b", 15000, homepage="https://github.com/wri/global-power-plant-database"),
 manifest("earth.naturalearth-ports", "Natural Earth Ports", "Major world ports from Natural Earth.", "maritime", "https://d2ad6b4ur7yvpq.cloudfront.net/naturalearth-3.3.0/ne_10m_ports.geojson", "geojson", 604800000, "#0284c7", 2000, homepage="https://www.naturalearthdata.com/"),
 manifest("earth.naturalearth-airports", "Natural Earth Airports", "Major world airports from Natural Earth.", "aviation", "https://d2ad6b4ur7yvpq.cloudfront.net/naturalearth-3.3.0/ne_10m_airports.geojson", "geojson", 604800000, "#3b82f6", 3000, homepage="https://www.naturalearthdata.com/"),
 manifest("earth.naturalearth-populated-places", "Natural Earth Populated Places", "World populated places and cities from Natural Earth.", "intelligence", "https://d2ad6b4ur7yvpq.cloudfront.net/naturalearth-3.3.0/ne_10m_populated_places_simple.geojson", "geojson", 604800000, "#e879f9", 8000, homepage="https://www.naturalearthdata.com/"),
 manifest("earth.naturalearth-geography-points", "Natural Earth Geography Points", "Named physical geography points from Natural Earth.", "intelligence", "https://d2ad6b4ur7yvpq.cloudfront.net/naturalearth-3.3.0/ne_10m_geography_regions_points.geojson", "geojson", 604800000, "#a3e635", 2000, homepage="https://www.naturalearthdata.com/"),
 manifest("earth.submarinecable-landing-points", "Submarine Cable Landing Points", "Global submarine cable landing stations published by TeleGeography's Submarine Cable Map.", "infrastructure", "https://www.submarinecablemap.com/api/v3/landing-point/landing-point-geo.json", "geojson", 604800000, "#06b6d4", 2000, homepage="https://www.submarinecablemap.com/"),
 manifest("earth.unesco-world-heritage", "UNESCO World Heritage Sites", "World Heritage properties with representative coordinates from UNESCO.", "intelligence", "https://whc.unesco.org/en/list/xml", "unesco-xml", 604800000, "#fbbf24", 2000, homepage="https://whc.unesco.org/en/list/"),
 manifest("earth.worldbank-country-centroids", "World Bank Country Centroids", "Country and economy reference points with capital city metadata from the World Bank API.", "economic", "https://api.worldbank.org/v2/country?format=json&per_page=400", "json-mapped", 604800000, "#fde047", 400, mapping=mapping("id", "latitude", "longitude", label="capitalCity"), array_path="[1]", homepage="https://datahelpdesk.worldbank.org/knowledgebase/topics/125590"),
 manifest("earth.gbif-species-occurrences", "GBIF Species Occurrences", "Global biodiversity occurrence records with coordinates from the Global Biodiversity Information Facility.", "intelligence", "https://api.gbif.org/v1/occurrence/search?limit=300&has_coordinate=true&has_geospatial_issue=false", "json-mapped", 86400000, "#65a30d", 300, mapping=mapping("key", "decimalLatitude", "decimalLongitude", label="species", timestamp="eventDate"), array_path="results", homepage="https://www.gbif.org/"),
 manifest("earth.obis-marine-species", "OBIS Marine Species Occurrences", "Ocean biodiversity occurrence records with coordinates from the Ocean Biodiversity Information System.", "maritime", "https://api.obis.org/v3/occurrence?size=300", "json-mapped", 86400000, "#14b8a6", 300, mapping=mapping("id", "decimalLatitude", "decimalLongitude", label="scientificName", timestamp="eventDate"), array_path="results", homepage="https://obis.org/"),
 manifest("earth.inaturalist-observations", "iNaturalist Recent Observations", "Recent global biodiversity observations with representative point locations from iNaturalist.", "intelligence", "https://api.inaturalist.org/v1/observations?per_page=200&order=desc&order_by=created_at", "json-mapped", 900000, "#22c55e", 200, mapping=mapping("id", "geojson.coordinates[1]", "geojson.coordinates[0]", label="species_guess", timestamp="time_observed_at"), array_path="results", homepage="https://www.inaturalist.org/"),
 manifest("earth.aviationweather-metar", "Aviation Weather METAR Reports", "Recent global METAR aviation weather observations from NOAA Aviation Weather Center.", "aviation", "https://aviationweather.gov/api/data/metar?format=json&hours=2&bbox=-180%2C-90%2C180%2C90", "json", 600000, "#38bdf8", 1000, homepage="https://aviationweather.gov/data/api/"),
 manifest("earth.aviationweather-pireps", "Aviation Weather PIREPs", "Recent pilot weather reports including turbulence, icing, clouds, and visibility from NOAA Aviation Weather Center.", "aviation", "https://aviationweather.gov/api/data/pirep?format=json&hours=2&bbox=-180%2C-90%2C180%2C90", "json", 600000, "#818cf8", 500, homepage="https://aviationweather.gov/data/api/"),
 manifest("earth.nasa-firms-fires", "NASA FIRMS Active Fires", "Near-real-time VIIRS active fire detections. Requires a free NASA FIRMS map key.", "natural-disaster", "https://firms.modaps.eosdis.nasa.gov/api/area/csv/${WWV_NASA_FIRMS_KEY}/VIIRS_SNPP_NRT/world/1", "csv", 1800000, "#ff4500", 10000, requires=["WWV_NASA_FIRMS_KEY"], homepage="https://firms.modaps.eosdis.nasa.gov/api/"),
 manifest("earth.openaq-locations", "OpenAQ Air Quality Locations", "Global air-quality monitoring locations. Requires a free OpenAQ API key.", "intelligence", "https://api.openaq.org/v3/locations?limit=1000", "json", 3600000, "#84cc16", 1000, auth={"type":"header","key":"X-API-Key","envVar":"WWV_OPENAQ_API_KEY"}, requires=["WWV_OPENAQ_API_KEY"], homepage="https://docs.openaq.org/"),
 manifest("earth.satnogs-ground-stations", "SatNOGS Ground Stations", "Community satellite ground stations registered with the SatNOGS open satellite communications network.", "space", "https://network.satnogs.org/api/stations/", "json", 21600000, "#c084fc", 1000, homepage="https://network.satnogs.org/"),
 manifest("earth.smithsonian-volcanic-activity", "Smithsonian Weekly Volcanic Activity", "Weekly volcanic unrest and eruption reports with coordinates from the Smithsonian Global Volcanism Program and USGS.", "natural-disaster", "https://volcano.si.edu/news/WeeklyVolcanoRSS.xml", "georss", 86400000, "#f97316", 100, headers={"User-Agent": "WorldWideView-Rust/0.1"}, homepage="https://volcano.si.edu/reports_weekly.cfm"),
]

def contextualize(source, anchor_label, latitude, longitude, theme, asset_class,
                  correlation_keywords, related_layers):
    source["x-wwv-source"].update({
        "anchorLabel": anchor_label,
        "anchorLatitude": latitude,
        "anchorLongitude": longitude,
        "theme": theme,
        "assetClass": asset_class,
        "correlationKeywords": correlation_keywords,
        "relatedLayers": related_layers,
    })
    for capability in ["news", "trading-correlation"]:
        if capability not in source["mcpCapabilities"]:
            source["mcpCapabilities"].append(capability)
    return source


def google_news_url(query):
    return (
        "https://news.google.com/rss/search?q="
        + urllib.parse.quote_plus(query)
        + "&hl=en-US&gl=US&ceid=US:en"
    )


def google_news_source(id_, name, description, category, query, anchor_label,
                       latitude, longitude, theme, asset_class, keywords, related_layers,
                       color="#f8fafc", max_entities=100):
    return contextualize(
        manifest(
            id_, name, description, category, google_news_url(query), "news-rss",
            900000, color, max_entities,
            homepage="https://news.google.com/", license_name="public RSS feed; article rights remain with publishers",
        ),
        anchor_label, latitude, longitude, theme, asset_class, keywords, related_layers,
    )


def yahoo_news_source(id_, name, description, query, anchor_label, latitude, longitude,
                      theme, asset_class, keywords, related_layers, color="#22d3ee"):
    url = (
        "https://query1.finance.yahoo.com/v1/finance/search?q="
        + urllib.parse.quote_plus(query)
        + "&newsCount=20&quotesCount=0"
    )
    return contextualize(
        manifest(
            id_, name, description, "economic", url, "yahoo-news", 900000, color, 20,
            homepage="https://finance.yahoo.com/news/", license_name="public API response; article rights remain with publishers",
        ),
        anchor_label, latitude, longitude, theme, asset_class, keywords, related_layers,
    )


def unique_keywords(keywords):
    return list(dict.fromkeys(keywords))


def chart_levels_source(id_, name, symbol, asset_class, anchor_label, latitude, longitude,
                        keywords, related_layers, color="#facc15"):
    url = (
        "https://query1.finance.yahoo.com/v8/finance/chart/"
        + urllib.parse.quote(symbol, safe="")
        + "?range=1y&interval=1d"
    )
    return contextualize(
        manifest(
            id_, name,
            f"Daily market key levels for {symbol}: moving averages (MSA), market-structure trend, 20-day and 52-week support/resistance, ATR, volatility, volume context, and pivot levels derived from one year of Yahoo Finance daily bars.",
            "economic", url, "yahoo-chart-levels", 900000, color, 1,
            homepage=f"https://finance.yahoo.com/quote/{urllib.parse.quote(symbol, safe='')}",
            license_name="public Yahoo Finance chart API response",
        ),
        anchor_label, latitude, longitude, "market-key-levels", asset_class, unique_keywords(keywords),
        related_layers,
    )


def options_source(id_, name, symbol, asset_class, anchor_label, latitude, longitude,
                   keywords, related_layers, color="#fb7185"):
    url = (
        "https://query1.finance.yahoo.com/v7/finance/options/"
        + urllib.parse.quote(symbol, safe="")
    )
    return contextualize(
        manifest(
            id_, name,
            f"Nearest-expiry options positioning for {symbol}: open-interest support/resistance, max pain, put/call ratios, ATM implied volatility, expected move, and options key levels for market-structure analysis (MSA).",
            "economic", url, "yahoo-options", 1800000, color, 1,
            homepage=f"https://finance.yahoo.com/quote/{urllib.parse.quote(symbol, safe='')}/options/",
            license_name="public Yahoo Finance options API response",
        ),
        anchor_label, latitude, longitude, "options-positioning", asset_class, unique_keywords(keywords),
        related_layers,
    )


def microstructure_source(id_, name, description, url, fmt, symbol, venue, anchor_label,
                          latitude, longitude, keywords, related_layers, color="#22d3ee",
                          poll_ms=30000, license_name="public exchange/market data API response"):
    return contextualize(
        manifest(
            id_, name, description, "economic", url, fmt, poll_ms, color, 30,
            homepage=url.split("/api/", 1)[0] if "/api/" in url else url,
            license_name=license_name,
        ),
        anchor_label, latitude, longitude, symbol.lower(), "crypto" if symbol.upper() in {"BTC", "ETH", "SOL", "CRYPTO"} else "fx",
        keywords, related_layers,
    )


def cftc_source(id_, name, report_format, market_filters, asset_class, anchor_label,
                latitude, longitude, keywords, related_layers, color="#facc15",
                positioning_basis="futures-only"):
    endpoint = "udgc-27he" if report_format == "cftc-cot-financial" else "rxbv-e226"
    clauses = []
    for market_filter in market_filters:
        escaped = market_filter.lower().replace("'", "''")
        clauses.append(f"lower(market_and_exchange_names) like '%{escaped}%'")
    query = {
        "$limit": "50",
        "$order": "report_date_as_yyyy_mm_dd DESC",
        "$where": "(" + " OR ".join(f"({clause})" for clause in clauses) + ") AND (futonly_or_combined='" + ("Combined" if positioning_basis == "futures-plus-options" else "FutOnly") + "')",
    }
    url = f"https://publicreporting.cftc.gov/resource/{endpoint}.json?" + urllib.parse.urlencode(query)
    source = contextualize(
        manifest(
            id_, name,
            f"Weekly CFTC {positioning_basis} commitments-of-traders positioning for {', '.join(market_filters)} contracts: open interest plus speculative/commercial long-short-net positioning for cross-asset correlation.",
            "economic", url, "cftc-cot-socrata", 21600000, color, 20,
            headers={"user-agent": "Mozilla/5.0", "accept": "text/plain,text/csv,*/*", "accept-language": "en-US,en;q=0.9"},
            homepage="https://www.cftc.gov/MarketReports/CommitmentsofTraders/index.htm",
            license_name="US government public data",
        ),
        anchor_label, latitude, longitude, "futures-positioning", asset_class,
        keywords, related_layers,
    )
    source["x-wwv-source"]["marketFilters"] = market_filters
    source["x-wwv-source"]["reportType"] = "financial-futures" if report_format == "cftc-cot-financial" else "disaggregated-futures"
    source["x-wwv-source"]["positioningBasis"] = positioning_basis
    return source


def rss_news_source(id_, name, description, url, category, anchor_label, latitude,
                    longitude, theme, asset_class, keywords, related_layers,
                    color="#f8fafc", headers=None):
    return contextualize(
        manifest(
            id_, name, description, category, url, "news-rss", 900000, color, 100,
            headers=headers, homepage=url.split("/id/", 1)[0] if "/id/" in url else url.rsplit("/", 2)[0],
            license_name="public RSS feed; article rights remain with publishers",
        ),
        anchor_label, latitude, longitude, theme, asset_class, keywords, related_layers,
    )



def worldbank_news_source(id_, name, description, content_type, anchor_label, latitude,
                          longitude, keywords, related_layers, color="#38bdf8"):
    encoded = content_type.replace(" ", "%20")
    url = ("https://search.worldbank.org/api/v2/news?format=json&rows=100&"
           "fct=displayconttype_exact,topic_exact,lang_exact,count_exact,admreg_exact&"
           f"src=cq55&apilang=en&lang_exact=English&displayconttype_exact={encoded}&os=0")
    source = rss_news_source(
        id_, name, description, url, "economic", anchor_label, latitude, longitude,
        "development-macro", "macro-political-risk", keywords, related_layers, color=color,
    )
    source["dataSource"]["format"] = "worldbank-news"
    source["dataSource"]["pollInterval"] = 3600000
    source["x-wwv-source"]["license"] = "World Bank public search API; content rights remain with the World Bank"
    return source


def worldbank_indicator_source(id_, name, description, indicator_code, indicator_name,
                               unit, keywords, related_layers, color="#facc15"):
    url = (f"https://api.worldbank.org/v2/country/all/indicator/{indicator_code}"
           "?format=json&per_page=2000&date=2019:2026")
    source = rss_news_source(
        id_, name, description, url, "economic", "World Bank Washington DC", 38.897, -77.036,
        "development-macro", "macro-political-risk", keywords, related_layers, color=color,
    )
    source["dataSource"]["format"] = "worldbank-indicator"
    source["dataSource"]["pollInterval"] = 86400000
    source["dataSource"]["license"] = "World Bank public API; CC-BY-4.0 data terms"
    source["rendering"]["maxEntities"] = 300
    source["x-wwv-source"]["indicatorCode"] = indicator_code
    source["x-wwv-source"]["indicatorName"] = indicator_name
    source["x-wwv-source"]["indicatorUnit"] = unit
    return source


def exclude_terms(source, terms):
    source["x-wwv-source"]["excludeKeywords"] = terms
    return source


def nasdaq_trader_source(id_, name, description, url, theme, keywords, related_layers,
                         max_entities=100, color="#38bdf8"):
    return contextualize(
        manifest(
            id_, name, description, "economic", url, "nasdaq-trader-rss", 300000,
            color, max_entities, homepage="https://www.nasdaqtrader.com/Trader.aspx",
            license_name="Nasdaq Trader public RSS data; usage subject to Nasdaq terms",
            cluster_enabled=True,
        ),
        "Nasdaq New York", 40.756, -73.986, theme, "equities", keywords,
        related_layers,
    )


def sec_company_filings_source(id_, name, cik, ticker, company, anchor_label, latitude,
                               longitude, sector, keywords, related_layers,
                               color="#c084fc"):
    padded_cik = str(cik).zfill(10)
    return contextualize(
        manifest(
            id_, name,
            f"Official SEC EDGAR corporate filings for {company} ({ticker}): material 8-K events, annual/quarterly results, ownership disclosures, insider filings, offering documents, report dates, accession identifiers, and filing links for event-driven trading correlation.",
            "economic", f"https://data.sec.gov/submissions/CIK{padded_cik}.json",
            "sec-company-filings", 3600000, color, 30,
            headers={"user-agent": "WorldWideView data integration contact@worldwideview.dev", "accept": "application/json"},
            homepage=f"https://www.sec.gov/edgar/browse/?CIK={cik}&owner=exclude",
            license_name="US SEC EDGAR public filing data",
        ),
        anchor_label, latitude, longitude, "corporate-filings", sector, keywords,
        related_layers,
    )




def sec_current_filings_source(id_, name, form_type, description, keywords, related_layers,
                               poll_ms=300000, color="#e879f9", query_type=None, accepted_forms=None):
    query = urllib.parse.urlencode({
        "action": "getcurrent",
        "type": query_type or form_type,
        "dateb": "",
        "owner": "include",
        "count": "40",
        "output": "atom",
    })
    source = contextualize(
        manifest(
            id_, name,
            description,
            "economic", "https://www.sec.gov/cgi-bin/browse-edgar?" + query,
            "sec-current-filings-atom", poll_ms, color, 40,
            headers={"user-agent": "WorldWideView data integration contact@worldwideview.dev", "accept": "application/atom+xml,application/xml,text/xml,*/*"},
            homepage="https://www.sec.gov/edgar/search/",
            license_name="US SEC EDGAR public filing data",
        ),
        "SEC Washington DC", 38.897, -77.036, "corporate-filings", "multi-asset",
        keywords, related_layers,
    )
    source["x-wwv-source"]["secFormTypes"] = accepted_forms or [form_type]
    return source




def eia_wpsr_source(id_, name, table, description, anchor_label, latitude, longitude,
                    keywords, related_layers, unit, value_kind, max_entities=30,
                    color="#fb923c"):
    source = contextualize(
        manifest(
            id_, name, description, "energy",
            f"https://ir.eia.gov/wpsr/table{table}.csv", "eia-wpsr-table", 21600000,
            color, max_entities,
            headers={"user-agent": "Mozilla/5.0", "accept": "text/csv,text/plain,*/*"},
            homepage="https://www.eia.gov/petroleum/supply/weekly/",
            license_name="US EIA public data",
        ),
        anchor_label, latitude, longitude, "energy-inventories", "energy-commodity",
        keywords, related_layers,
    )
    source["x-wwv-source"]["unit"] = unit
    source["x-wwv-source"]["valueKind"] = value_kind
    return source


def finra_short_volume_source():
    return contextualize(
        manifest(
            "earth.finra-daily-short-volume", "FINRA Daily Short Sale Volume",
            "Official FINRA consolidated daily short-sale volume across NMS securities, including aggregate market flow and the highest-volume symbols with short ratios, exempt volume, market facilities, key thresholds, ticker correlation keys, and market-structure analysis.",
            "economic", "https://cdn.finra.org/equity/regsho/daily/CNMSshvol{finra-short-volume-date}.txt", "finra-short-volume", 3600000,
            "#facc15", 101,
            headers={"user-agent": "Mozilla/5.0", "accept": "text/plain,text/csv,*/*"},
            homepage="https://www.finra.org/finra-data/browse-catalog/short-sale-volume-data/daily-short-sale-volume-files",
            license_name="FINRA public short-sale volume data",
        ),
        "US consolidated equity market", 40.706, -74.011, "equity-short-flow", "equities",
        ["short-selling", "equities", "market-microstructure", "positioning", "options"],
        ["earth.cboe-daily-options-market-statistics", "earth.options-sp500-spy", "earth.keylevels-sp500", "earth.sec-current-form4-insiders"],
    )


def caiso_power_price_source():
    return contextualize(
        manifest(
            "earth.caiso-real-time-power-prices", "CAISO Real-Time Power Prices",
            "Official CAISO five-minute real-time locational marginal prices for the NP15, SP15, and ZP26 California trading hubs, including energy/congestion/loss components, UTC-day ranges, latest price levels, power-market key levels, and market-structure analysis for energy trading correlation.",
            "energy", "https://oasis.caiso.com/oasisapi/SingleZip?resultformat=6&queryname=PRC_INTVL_LMP&version=1&market_run_id=RTM&startdatetime={caiso-date}T00:00-0000&enddatetime={caiso-date}T23:59-0000&node=TH_NP15_GEN-APND%2CTH_SP15_GEN-APND%2CTH_ZP26_GEN-APND", "caiso-lmp", 300000,
            "#fb923c", 3,
            headers={"user-agent": "WorldWideView-Rust/0.1", "accept": "application/zip,text/csv,*/*"},
            homepage="https://oasis.caiso.com/mrioasis/logon.do",
            license_name="CAISO public OASIS data",
        ),
        "California ISO power market", 36.778, -119.418, "power-markets", "energy",
        ["power", "electricity", "lmp", "congestion", "natural-gas", "california", "energy-trading"],
        ["earth.eia-weekly-natural-gas-storage", "earth.eia-weekly-petroleum-balance", "earth.wri-power-plants", "earth.gdelt-global-news-events"],
    )


def caiso_net_demand_source():
    return contextualize(
        manifest(
            "earth.caiso-demand-net-demand", "CAISO Demand and Net Demand",
            "Official CAISO five-minute current demand and net demand with hour-ahead forecast error, renewable demand reduction, demand response, duck-curve ramps, operating-day key levels, and market-structure analysis for California power and natural-gas trading.",
            "energy", "https://www.caiso.com/outlook/current/netdemand.csv", "caiso-net-demand", 300000,
            "#0f766e", 1,
            headers={"user-agent": "WorldWideView-Rust/0.1", "accept": "text/csv,*/*"},
            homepage="https://www.caiso.com/todays-outlook/demand",
            license_name="CAISO public outlook data",
        ),
        "California ISO system operations", 38.582, -121.493, "power-markets", "energy",
        ["power", "electricity", "demand", "net-demand", "duck-curve", "renewables", "california", "energy-trading"],
        ["earth.caiso-real-time-power-prices", "earth.caiso-generation-fuel-mix", "earth.eia-weekly-natural-gas-storage", "earth.gdelt-global-news-events"],
    )


def caiso_fuel_mix_source():
    return contextualize(
        manifest(
            "earth.caiso-generation-fuel-mix", "CAISO Generation Fuel Mix",
            "Official CAISO five-minute generation output by fuel type with solar/wind/gas/battery/import levels, operating-day key levels, output shares, renewable and storage correlation metadata, and market-structure analysis for power and gas trading.",
            "energy", "https://www.caiso.com/outlook/current/fuelsource.csv", "caiso-fuel-mix", 300000,
            "#84cc16", 13,
            headers={"user-agent": "WorldWideView-Rust/0.1", "accept": "text/csv,*/*"},
            homepage="https://www.caiso.com/todays-outlook/supply",
            license_name="CAISO public outlook data",
        ),
        "California ISO system operations", 38.582, -121.493, "power-markets", "energy",
        ["power", "electricity", "fuel-mix", "solar", "wind", "natural-gas", "batteries", "california", "energy-trading"],
        ["earth.caiso-real-time-power-prices", "earth.caiso-demand-net-demand", "earth.eia-weekly-natural-gas-storage", "earth.gdelt-global-news-events"],
    )


def caiso_ra_capacity_source():
    return contextualize(
        manifest(
            "earth.caiso-resource-adequacy-outlook", "CAISO Resource Adequacy Outlook",
            "Official CAISO seven-day resource-adequacy capacity versus demand and reserve requirements with tightest forward intervals, reserve-adjusted cushions, scarcity state, key levels, and market-structure analysis for power and gas trading.",
            "energy", "https://www.caiso.com/outlook/current/rtm_forecast_7day.csv", "caiso-ra-capacity", 900000,
            "#dc2626", 1,
            headers={"user-agent": "WorldWideView-Rust/0.1", "accept": "text/csv,*/*"},
            homepage="https://www.caiso.com/todays-outlook/demand",
            license_name="CAISO public outlook data",
        ),
        "California ISO system operations", 38.582, -121.493, "power-markets", "energy",
        ["power", "electricity", "resource-adequacy", "capacity", "reserve-margin", "scarcity", "california", "energy-trading"],
        ["earth.caiso-demand-net-demand", "earth.caiso-real-time-power-prices", "earth.caiso-generation-fuel-mix", "earth.gdelt-global-news-events"],
    )


def nyiso_power_price_source():
    return contextualize(
        manifest(
            "earth.nyiso-real-time-power-prices", "NYISO Real-Time Power Prices",
            "Official NYISO integrated hourly real-time zonal LBMP for New York power zones and neighboring market interfaces, including marginal loss/congestion components, cross-zone spreads, operating-day key levels, and market-structure analysis for power trading correlation.",
            "energy", "https://mis.nyiso.com/public/csv/rtlbmp/{nyiso-date}rtlbmp_zone.csv", "nyiso-lbmp", 300000,
            "#fde047", 15,
            headers={"user-agent": "WorldWideView-Rust/0.1", "accept": "text/csv,*/*"},
            homepage="https://mis.nyiso.com/public/P-24Alist.htm",
            license_name="NYISO public market information",
        ),
        "New York ISO power market", 42.65, -73.76, "power-markets", "energy",
        ["power", "electricity", "lbmp", "congestion", "natural-gas", "new-york", "energy-trading"],
        ["earth.caiso-real-time-power-prices", "earth.eia-weekly-natural-gas-storage", "earth.wri-power-plants", "earth.gdelt-global-news-events"],
    )


def ercot_fuel_mix_source():
    return contextualize(
        manifest(
            "earth.ercot-generation-fuel-mix", "ERCOT Texas Generation Fuel Mix",
            "Official ERCOT five-minute generation output by fuel type with wind/solar/gas/storage output, monthly capacity utilization, operating-day key levels, output shares, and market-structure analysis for Texas power and natural-gas trading.",
            "energy", "https://www.ercot.com/api/1/services/read/dashboards/fuel-mix.json", "ercot-fuel-mix", 300000,
            "#84cc16", 10,
            headers={"user-agent": "WorldWideView-Rust/0.1", "accept": "application/json"},
            homepage="https://www.ercot.com/gridinfo/fuelmix",
            license_name="ERCOT public dashboard data",
        ),
        "ERCOT system operations", 30.267, -97.743, "power-markets", "energy",
        ["power", "electricity", "fuel-mix", "wind", "solar", "natural-gas", "storage", "texas", "energy-trading"],
        ["earth.ercot-real-time-power-prices", "earth.ercot-supply-demand-balance", "earth.eia-weekly-natural-gas-storage", "earth.gdelt-global-news-events"],
    )


def ercot_supply_demand_source():
    return contextualize(
        manifest(
            "earth.ercot-supply-demand-balance", "ERCOT Texas Supply-Demand Balance",
            "Official ERCOT five-minute demand, committed capacity, reserve margin, and seven-day hourly supply-demand forecast with scarcity state, forward reserve floors, demand key levels, and market-structure analysis for power and gas trading.",
            "energy", "https://www.ercot.com/api/1/services/read/dashboards/supply-demand.json", "ercot-supply-demand", 300000,
            "#ef4444", 1,
            headers={"user-agent": "WorldWideView-Rust/0.1", "accept": "application/json"},
            homepage="https://www.ercot.com/gridinfo/supply-demand",
            license_name="ERCOT public dashboard data",
        ),
        "ERCOT system operations", 30.267, -97.743, "power-markets", "energy",
        ["power", "electricity", "demand", "reserve-margin", "scarcity", "texas", "energy-trading"],
        ["earth.ercot-real-time-power-prices", "earth.ercot-generation-fuel-mix", "earth.eia-weekly-natural-gas-storage", "earth.gdelt-global-news-events"],
    )


def nyiso_fuel_mix_source():
    return contextualize(
        manifest(
            "earth.nyiso-generation-fuel-mix", "NYISO Generation Fuel Mix",
            "Official NYISO five-minute generation output by fuel category with dual-fuel/gas/nuclear/hydro/wind output, operating-day key levels, output shares, and market-structure analysis for New York power and natural-gas trading.",
            "energy", "https://mis.nyiso.com/public/csv/rtfuelmix/{nyiso-date}rtfuelmix.csv", "nyiso-fuel-mix", 300000,
            "#84cc16", 12,
            headers={"user-agent": "WorldWideView-Rust/0.1", "accept": "text/csv,*/*"},
            homepage="https://mis.nyiso.com/public/P-58list.htm",
            license_name="NYISO public market information",
        ),
        "New York ISO system operations", 42.65, -73.76, "power-markets", "energy",
        ["power", "electricity", "fuel-mix", "dual-fuel", "natural-gas", "nuclear", "hydro", "new-york", "energy-trading"],
        ["earth.nyiso-real-time-power-prices", "earth.nyiso-load-forecast", "earth.eia-weekly-natural-gas-storage", "earth.gdelt-global-news-events"],
    )


def nyiso_load_forecast_source():
    return contextualize(
        manifest(
            "earth.nyiso-load-forecast", "NYISO Zonal Load Forecast",
            "Official NYISO hourly zonal load forecast for all New York power zones and system total with peak/trough timing, hourly ramps, key levels, and market-structure analysis for power, gas, congestion, and scarcity trading.",
            "energy", "https://mis.nyiso.com/public/csv/isolf/{nyiso-date}isolf.csv", "nyiso-load-forecast", 900000,
            "#0f766e", 12,
            headers={"user-agent": "WorldWideView-Rust/0.1", "accept": "text/csv,*/*"},
            homepage="https://mis.nyiso.com/public/P-7list.htm",
            license_name="NYISO public market information",
        ),
        "New York ISO system operations", 42.65, -73.76, "power-markets", "energy",
        ["power", "electricity", "load-forecast", "demand", "scarcity", "new-york", "energy-trading"],
        ["earth.nyiso-real-time-power-prices", "earth.nyiso-generation-fuel-mix", "earth.eia-weekly-natural-gas-storage", "earth.gdelt-global-news-events"],
    )


def ercot_system_demand_source():
    return contextualize(
        manifest(
            "earth.ercot-system-demand", "ERCOT Texas System Demand",
            "Official ERCOT hourly system demand with current/day-ahead forecast error, high-sustained-limit supply cushion, forward cushion floor, hourly ramps, key levels, and market-structure analysis for Texas power and gas trading.",
            "energy", "https://www.ercot.com/api/1/services/read/dashboards/system-wide-demand.json", "ercot-system-demand", 300000,
            "#0f766e", 1,
            headers={"user-agent": "WorldWideView-Rust/0.1", "accept": "application/json"},
            homepage="https://www.ercot.com/gridinfo/load",
            license_name="ERCOT public dashboard data",
        ),
        "ERCOT system operations", 30.267, -97.743, "power-markets", "energy",
        ["power", "electricity", "system-demand", "forecast-error", "scarcity", "texas", "energy-trading"],
        ["earth.ercot-real-time-power-prices", "earth.ercot-supply-demand-balance", "earth.ercot-generation-fuel-mix", "earth.gdelt-global-news-events"],
    )


def ercot_ancillary_services_source():
    return contextualize(
        manifest(
            "earth.ercot-ancillary-services", "ERCOT Frequency and Ancillary Reserves",
            "Official ERCOT ten-second grid frequency plus regulation, responsive, non-spinning, and contingency reserve posture with frequency excursions, reserve totals, key levels, and market-structure analysis for power scarcity trading.",
            "energy", "https://www.ercot.com/api/1/services/read/dashboards/ancillary-services.json", "ercot-ancillary-services", 60000,
            "#f97316", 1,
            headers={"user-agent": "WorldWideView-Rust/0.1", "accept": "application/json"},
            homepage="https://www.ercot.com/gridinfo/frequency",
            license_name="ERCOT public dashboard data",
        ),
        "ERCOT system operations", 30.267, -97.743, "power-markets", "energy",
        ["power", "electricity", "frequency", "ancillary-services", "regulation", "reserves", "texas", "energy-trading"],
        ["earth.ercot-real-time-power-prices", "earth.ercot-system-demand", "earth.ercot-generation-fuel-mix", "earth.gdelt-global-news-events"],
    )


def ercot_dc_tie_flows_source():
    return contextualize(
        manifest(
            "earth.ercot-dc-tie-flows", "ERCOT DC Tie Flows",
            "Official ERCOT five-minute DC tie interchange flows across northern, eastern, Laredo, and Rio Grande interfaces with signed flow ranges, reversal counts, key levels, and market-structure analysis for regional power arbitrage and scarcity trading.",
            "energy", "https://www.ercot.com/api/1/services/read/dashboards/dc-tie-flows.json", "ercot-dc-tie-flows", 300000,
            "#38bdf8", 4,
            headers={"user-agent": "WorldWideView-Rust/0.1", "accept": "application/json"},
            homepage="https://www.ercot.com/gridinfo/dctie",
            license_name="ERCOT public dashboard data",
        ),
        "ERCOT system operations", 30.267, -97.743, "power-markets", "energy",
        ["power", "electricity", "dc-tie", "interchange", "transmission", "texas", "energy-trading"],
        ["earth.ercot-real-time-power-prices", "earth.ercot-system-demand", "earth.ercot-ancillary-services", "earth.gdelt-global-news-events"],
    )


def elexon_power_price_source():
    return contextualize(
        manifest(
            "earth.elexon-uk-power-market-index", "Elexon UK Energy Market Index",
            "Official Elexon Market Index Data for Great Britain wholesale electricity trading across APX and N2EX market-index providers, including half-hour prices/volumes, volume-weighted averages, UTC-day key levels, and market-structure analysis for UK power and gas trading correlation.",
            "energy", "https://data.elexon.co.uk/bmrs/api/v1/balancing/pricing/market-index?from={utc-date}T00:00Z&to={utc-date}T23:59Z", "elexon-market-index", 900000,
            "#fbbf24", 2,
            headers={"user-agent": "WorldWideView-Rust/0.1", "accept": "application/json"},
            homepage="https://bmrs.elexon.co.uk/api-documentation/endpoint/balancing/pricing/market-index",
            license_name="Elexon public market data",
        ),
        "Great Britain wholesale power market", 51.507, -0.128, "power-markets", "energy",
        ["power", "electricity", "market-index", "united-kingdom", "natural-gas", "energy-trading"],
        ["earth.nyiso-real-time-power-prices", "earth.caiso-real-time-power-prices", "earth.eia-weekly-natural-gas-storage", "earth.gdelt-global-news-events"],
    )


def elexon_system_prices_source():
    return contextualize(
        manifest(
            "earth.elexon-gb-system-prices", "Elexon GB Energy System Prices",
            "Official Elexon Great Britain balancing-system Sell and Buy Prices with net imbalance volume, accepted offer/bid volumes, scarcity/defaulting flags, settlement-period key levels, and market-structure analysis for UK power and gas trading correlation.",
            "energy", "https://data.elexon.co.uk/bmrs/api/v1/balancing/settlement/system-prices/{elexon-settlement-date}", "elexon-system-prices", 900000,
            "#fb923c", 2,
            headers={"user-agent": "WorldWideView-Rust/0.1", "accept": "application/json"},
            homepage="https://bmrs.elexon.co.uk/system-prices",
            license_name="Elexon public market data",
        ),
        "Great Britain balancing market", 51.507, -0.128, "power-markets", "energy",
        ["power", "electricity", "system-price", "balancing-market", "united-kingdom", "natural-gas", "energy-trading"],
        ["earth.elexon-uk-power-market-index", "earth.eia-weekly-natural-gas-storage", "earth.nyiso-real-time-power-prices", "earth.gdelt-global-news-events"],
    )


def elexon_generation_mix_source():
    return contextualize(
        manifest(
            "earth.elexon-gb-generation-mix", "Elexon GB Energy Generation Mix",
            "Official Elexon five-minute Great Britain generation outturn by fuel type, including gas, coal, wind, nuclear, hydro, biomass, storage, and interconnector imports/exports with output key levels, net-generation shares, operating states, and market-structure analysis for power and gas trading correlation.",
            "energy", "https://data.elexon.co.uk/bmrs/api/v1/datasets/FUELINST?publishDateTimeFrom={elexon-publish-date}T00:00Z&publishDateTimeTo={elexon-publish-date}T23:59Z", "elexon-generation-mix", 300000,
            "#fb923c", 24,
            headers={"user-agent": "WorldWideView-Rust/0.1", "accept": "application/json"},
            homepage="https://bmrs.elexon.co.uk/api-documentation/endpoint/datasets/FUELINST",
            license_name="Elexon public market data",
        ),
        "Great Britain electricity generation fleet", 51.507, -0.128, "power-markets", "energy",
        ["power", "electricity", "generation-mix", "natural-gas", "wind", "interconnector", "united-kingdom", "energy-trading"],
        ["earth.elexon-gb-system-prices", "earth.elexon-uk-power-market-index", "earth.eia-weekly-natural-gas-storage", "earth.gdelt-global-news-events"],
    )


def ieso_power_price_source():
    return contextualize(
        manifest(
            "earth.ieso-ontario-zonal-power-prices", "IESO Ontario Energy Zonal Prices",
            "Official IESO real-time five-minute virtual zonal electricity prices across nine Ontario transaction zones, including loss/congestion components, same-interval cross-zone spreads, current-hour key levels, and market-structure analysis for Canadian energy trading.",
            "energy", "https://reports-public.ieso.ca/public/RealtimeZonalEnergyPrices/PUB_RealtimeZonalEnergyPrices.xml", "ieso-zonal-prices", 300000,
            "#fb923c", 9,
            headers={"user-agent": "WorldWideView-Rust/0.1", "accept": "application/xml"},
            homepage="https://reports-public.ieso.ca/public/RealtimeZonalEnergyPrices/",
            license_name="IESO public market data",
        ),
        "Ontario electricity market", 43.653, -79.383, "power-markets", "energy",
        ["power", "electricity", "ontario", "canada", "zonal-price", "natural-gas", "energy-trading"],
        ["earth.nyiso-real-time-power-prices", "earth.caiso-real-time-power-prices", "earth.elexon-uk-power-market-index", "earth.eia-weekly-natural-gas-storage", "earth.gdelt-global-news-events"],
    )


def ercot_power_price_source():
    return contextualize(
        manifest(
            "earth.ercot-real-time-power-prices", "ERCOT Texas Energy Hub Prices",
            "Official ERCOT real-time fifteen-minute hub electricity settlement prices across Texas trading hubs, including hub-average benchmarks, cross-hub congestion spreads, negative-price renewable stress, operating-day key levels, volatility, and market-structure analysis for US energy trading.",
            "energy", "https://www.ercot.com/api/1/services/read/dashboards/systemWidePrices.json", "ercot-realtime-prices", 300000,
            "#fb923c", 6,
            headers={"user-agent": "Mozilla/5.0", "accept": "application/json"},
            homepage="https://www.ercot.com/marketinfo/prices",
            license_name="ERCOT public market data",
        ),
        "ERCOT Texas electricity market", 30.267, -97.743, "power-markets", "energy",
        ["power", "electricity", "ercot", "texas", "hub-price", "natural-gas", "renewables", "energy-trading"],
        ["earth.caiso-real-time-power-prices", "earth.nyiso-real-time-power-prices", "earth.ieso-ontario-zonal-power-prices", "earth.eia-weekly-natural-gas-storage", "earth.gdelt-global-news-events"],
    )


def ieso_fuel_mix_source():
    return contextualize(
        manifest(
            "earth.ieso-generation-fuel-mix", "IESO Ontario Generation Fuel Mix",
            "Official IESO hourly generator output by fuel type with nuclear/gas/hydro/wind/solar output, output-quality flags, operating-day key levels, output shares, and market-structure analysis for Ontario power and gas trading.",
            "energy", "https://reports-public.ieso.ca/public/GenOutputbyFuelHourly/PUB_GenOutputbyFuelHourly.xml", "ieso-fuel-mix", 900000,
            "#84cc16", 7,
            headers={"user-agent": "WorldWideView-Rust/0.1", "accept": "application/xml,text/xml,*/*"},
            homepage="https://reports-public.ieso.ca/public/GenOutputbyFuelHourly/",
            license_name="IESO public market data",
        ),
        "IESO system operations", 43.653, -79.383, "power-markets", "energy",
        ["power", "electricity", "fuel-mix", "nuclear", "hydro", "natural-gas", "ontario", "energy-trading"],
        ["earth.ieso-ontario-zonal-power-prices", "earth.ieso-intertie-flows", "earth.eia-weekly-natural-gas-storage", "earth.gdelt-global-news-events"],
    )


def ieso_intertie_flows_source():
    return contextualize(
        manifest(
            "earth.ieso-intertie-flows", "IESO Ontario Intertie Flows",
            "Official IESO five-minute actual intertie flows versus hourly schedules across Manitoba, Michigan, Minnesota, New York, and Quebec interfaces with signed flow ranges, reversals, key levels, and market-structure analysis for regional power arbitrage.",
            "energy", "https://reports-public.ieso.ca/public/IntertieScheduleFlow/PUB_IntertieScheduleFlow.xml", "ieso-intertie-flows", 300000,
            "#38bdf8", 14,
            headers={"user-agent": "WorldWideView-Rust/0.1", "accept": "application/xml,text/xml,*/*"},
            homepage="https://reports-public.ieso.ca/public/IntertieScheduleFlow/",
            license_name="IESO public market data",
        ),
        "IESO system operations", 43.653, -79.383, "power-markets", "energy",
        ["power", "electricity", "intertie", "interchange", "transmission", "ontario", "energy-trading"],
        ["earth.ieso-ontario-zonal-power-prices", "earth.ieso-generation-fuel-mix", "earth.nyiso-real-time-power-prices", "earth.gdelt-global-news-events"],
    )


def ieso_rt_intertie_lmp_source():
    return contextualize(
        manifest(
            "earth.ieso-realtime-intertie-lmp", "IESO Real-Time Intertie Power Prices",
            "Official IESO five-minute real-time intertie energy LMPs across Quebec, New York, Michigan, Minnesota, and Manitoba interfaces with loss/congestion components, current-hour key levels, and market-structure analysis for power arbitrage trading.",
            "energy", "https://reports-public.ieso.ca/public/RealTimeIntertieLMP/PUB_RealTimeIntertieLMP.xml", "ieso-rt-intertie-lmp", 300000,
            "#38bdf8", 18,
            headers={"user-agent": "WorldWideView-Rust/0.1", "accept": "application/xml,text/xml,*/*"},
            homepage="https://reports-public.ieso.ca/public/RealTimeIntertieLMP/",
            license_name="IESO public market data",
        ),
        "IESO system operations", 43.653, -79.383, "power-markets", "energy",
        ["power", "electricity", "intertie", "lmp", "congestion", "ontario", "energy-trading"],
        ["earth.ieso-intertie-flows", "earth.ieso-generation-fuel-mix", "earth.nyiso-real-time-power-prices", "earth.gdelt-global-news-events"],
    )


def ieso_variable_generation_forecast_source():
    return contextualize(
        manifest(
            "earth.ieso-variable-generation-forecast", "IESO Ontario Wind Solar Forecast",
            "Official IESO hourly wind and solar generation forecasts by market participant/embedded organization type and Ontario zone with peak timing, 24-hour energy, ramp risk, forecast key levels, and market-structure analysis for power and gas trading.",
            "energy", "https://reports-public.ieso.ca/public/VGForecastSummary/PUB_VGForecastSummary.xml", "ieso-variable-generation-forecast", 900000,
            "#84cc16", 40,
            headers={"user-agent": "WorldWideView-Rust/0.1", "accept": "application/xml,text/xml,*/*"},
            homepage="https://reports-public.ieso.ca/public/VGForecastSummary/",
            license_name="IESO public market data",
        ),
        "IESO system operations", 43.653, -79.383, "power-markets", "energy",
        ["power", "electricity", "wind", "solar", "renewables", "forecast", "ontario", "energy-trading"],
        ["earth.ieso-generation-fuel-mix", "earth.ieso-ontario-zonal-power-prices", "earth.ieso-realtime-intertie-lmp", "earth.eia-weekly-natural-gas-storage"],
    )


def ieso_adequacy_source():
    return contextualize(
        manifest(
            "earth.ieso-supply-adequacy", "IESO Ontario Supply Adequacy",
            "Official IESO hourly supply-adequacy outlook with forecast demand, total requirements, excess capacity/energy, reserve requirements, fuel capacity and outage risk, scarcity states, key levels, and market-structure analysis for Ontario power trading.",
            "energy", "https://reports-public.ieso.ca/public/Adequacy3/PUB_Adequacy3.xml", "ieso-adequacy", 900000,
            "#f97316", 9,
            headers={"user-agent": "WorldWideView-Rust/0.1", "accept": "application/xml,text/xml,*/*"},
            homepage="https://reports-public.ieso.ca/public/Adequacy3/",
            license_name="IESO public market data",
        ),
        "IESO system operations", 43.653, -79.383, "power-markets", "energy",
        ["power", "electricity", "adequacy", "capacity", "reserve-margin", "scarcity", "ontario", "energy-trading"],
        ["earth.ieso-generation-fuel-mix", "earth.ieso-variable-generation-forecast", "earth.ieso-ontario-zonal-power-prices", "earth.eia-weekly-natural-gas-storage"],
    )


def ieso_dayahead_zonal_price_source():
    return contextualize(
        manifest(
            "earth.ieso-dayahead-zonal-power-price", "IESO Day-Ahead Ontario Power Price",
            "Official IESO hourly day-ahead Ontario zonal electricity prices with peak/trough timing, loss and congestion components, hourly ramp risk, key levels, and market-structure analysis for power and gas trading.",
            "energy", "https://reports-public.ieso.ca/public/DAHourlyOntarioZonalPrice/PUB_DAHourlyOntarioZonalPrice.xml", "ieso-da-zonal-price", 900000,
            "#f97316", 1,
            headers={"user-agent": "WorldWideView-Rust/0.1", "accept": "application/xml,text/xml,*/*"},
            homepage="https://reports-public.ieso.ca/public/DAHourlyOntarioZonalPrice/",
            license_name="IESO public market data",
        ),
        "IESO system operations", 43.653, -79.383, "power-markets", "energy",
        ["power", "electricity", "day-ahead", "ontario", "energy-trading", "scarcity", "natural-gas"],
        ["earth.ieso-ontario-zonal-power-prices", "earth.ieso-supply-adequacy", "earth.ieso-generation-fuel-mix", "earth.eia-weekly-natural-gas-storage"],
    )


def ieso_dayahead_intertie_lmp_source():
    return contextualize(
        manifest(
            "earth.ieso-dayahead-intertie-lmp", "IESO Day-Ahead Intertie Power Prices",
            "Official IESO hourly day-ahead intertie energy LMPs across Quebec, New York, Michigan, Minnesota, and Manitoba interfaces with loss/congestion components, forward key levels, and market-structure analysis for power arbitrage trading.",
            "energy", "https://reports-public.ieso.ca/public/DAHourlyIntertieLMP/PUB_DAHourlyIntertieLMP.xml", "ieso-da-intertie-lmp", 900000,
            "#38bdf8", 18,
            headers={"user-agent": "WorldWideView-Rust/0.1", "accept": "application/xml,text/xml,*/*"},
            homepage="https://reports-public.ieso.ca/public/DAHourlyIntertieLMP/",
            license_name="IESO public market data",
        ),
        "IESO system operations", 43.653, -79.383, "power-markets", "energy",
        ["power", "electricity", "day-ahead", "intertie", "lmp", "congestion", "ontario", "energy-trading"],
        ["earth.ieso-realtime-intertie-lmp", "earth.ieso-intertie-flows", "earth.ieso-dayahead-zonal-power-price", "earth.nyiso-real-time-power-prices"],
    )


def ieso_rt_intertie_or_lmp_source():
    return contextualize(
        manifest(
            "earth.ieso-realtime-intertie-or-lmp", "IESO Real-Time Operating Reserve Prices",
            "Official IESO five-minute real-time intertie operating-reserve LMPs for 10-minute non-synchronized and 30-minute reserve products across neighboring-market interfaces with congestion components, scarcity states, current-hour key levels, and market-structure analysis.",
            "energy", "https://reports-public.ieso.ca/public/RealTimeIntertieORLMP/PUB_RealTimeIntertieORLMP.xml", "ieso-rt-intertie-or-lmp", 300000,
            "#f97316", 36,
            headers={"user-agent": "WorldWideView-Rust/0.1", "accept": "application/xml,text/xml,*/*"},
            homepage="https://reports-public.ieso.ca/public/RealTimeIntertieORLMP/",
            license_name="IESO public market data",
        ),
        "IESO system operations", 43.653, -79.383, "power-markets", "energy",
        ["power", "electricity", "operating-reserve", "ancillary-services", "scarcity", "intertie", "ontario", "energy-trading"],
        ["earth.ieso-realtime-intertie-lmp", "earth.ieso-supply-adequacy", "earth.ieso-intertie-flows", "earth.ieso-generation-fuel-mix"],
    )


def aemo_tradingis_source():
    return contextualize(
        manifest(
            "earth.aemo-nem-power-market", "AEMO Australian NEM Power Market",
            "Official AEMO five-minute National Electricity Market regional power prices, frequency-control ancillary-service prices, and signed interconnector flows across NSW, Queensland, South Australia, Tasmania, and Victoria with scarcity states, key levels, MSA, and energy-trading correlations.",
            "energy", "https://nemweb.com.au/Reports/CURRENT/TradingIS_Reports/", "aemo-tradingis", 300000,
            "#f97316", 12,
            headers={"user-agent": "WorldWideView-Rust/0.1", "accept": "text/html,text/xml,*/*"},
            homepage="https://nemweb.com.au/Reports/CURRENT/TradingIS_Reports/",
            license_name="AEMO public market data",
        ),
        "AEMO National Electricity Market", -33.8688, 151.2093, "power-markets", "energy",
        ["power", "electricity", "australia", "nem", "interconnector", "ancillary-services", "energy-trading", "scarcity"],
        ["earth.eia-weekly-natural-gas-storage", "earth.elexon-gb-system-prices", "earth.ieso-realtime-intertie-or-lmp", "earth.gdelt-global-news-events"],
    )


def aemo_dispatchis_source():
    return contextualize(
        manifest(
            "earth.aemo-nem-dispatch-balance", "AEMO Australian NEM Dispatch Balance",
            "Official AEMO five-minute regional dispatch demand, available generation, reserve margins, renewable output, storage state, net interchange, and constrained interconnector limits with scarcity/congestion states, key levels, MSA, and energy-trading correlations.",
            "energy", "https://nemweb.com.au/Reports/CURRENT/DispatchIS_Reports/", "aemo-dispatchis", 300000,
            "#84cc16", 12,
            headers={"user-agent": "WorldWideView-Rust/0.1", "accept": "text/html,text/xml,*/*"},
            homepage="https://nemweb.com.au/Reports/CURRENT/DispatchIS_Reports/",
            license_name="AEMO public market data",
        ),
        "AEMO National Electricity Market", -33.8688, 151.2093, "power-markets", "energy",
        ["power", "electricity", "australia", "nem", "dispatch", "renewables", "storage", "reserve-margin", "energy-trading"],
        ["earth.aemo-nem-power-market", "earth.eia-weekly-natural-gas-storage", "earth.ieso-supply-adequacy", "earth.gdelt-global-news-events"],
    )


def aemo_predispatch_source():
    return contextualize(
        manifest(
            "earth.aemo-nem-predispatch-curves", "AEMO Australian NEM Predispatch Curves",
            "Official AEMO half-hour predispatch forward power prices, demand, renewable output, storage dispatch, net interchange, and interconnector congestion curves with scarcity states, key levels, MSA, and energy-trading correlations.",
            "energy", "https://nemweb.com.au/Reports/CURRENT/PredispatchIS_Reports/", "aemo-predispatch", 1800000,
            "#fb923c", 12,
            headers={"user-agent": "WorldWideView-Rust/0.1", "accept": "text/html,text/xml,*/*"},
            homepage="https://nemweb.com.au/Reports/CURRENT/PredispatchIS_Reports/",
            license_name="AEMO public market data",
        ),
        "AEMO National Electricity Market", -33.8688, 151.2093, "power-markets", "energy",
        ["power", "electricity", "australia", "nem", "predispatch", "forward-prices", "renewables", "storage", "energy-trading"],
        ["earth.aemo-nem-power-market", "earth.aemo-nem-dispatch-balance", "earth.ieso-dayahead-zonal-power-price", "earth.eia-weekly-natural-gas-storage"],
    )


def miso_power_price_source():
    return contextualize(
        manifest(
            "earth.miso-real-time-power-prices", "MISO Energy Hub Prices",
            "Official MISO real-time five-minute consolidated hub electricity prices across major Midwest, North, and South trading hubs, including loss/congestion components, ancillary reserve prices, cross-hub spatial key levels, and market-structure analysis for US energy trading.",
            "energy", "https://public-api.misoenergy.org/api/MarketPricing/GetLmpConsolidatedTable", "miso-hub-prices", 300000,
            "#fb923c", 8,
            headers={"user-agent": "Mozilla/5.0", "accept": "application/json"},
            homepage="https://www.misoenergy.org/markets-and-operations/rtdataapis/",
            license_name="MISO public market data",
        ),
        "MISO Midwest electricity market", 41.878, -87.630, "power-markets", "energy",
        ["power", "electricity", "miso", "midwest", "hub-price", "natural-gas", "transmission-congestion", "energy-trading"],
        ["earth.ercot-real-time-power-prices", "earth.caiso-real-time-power-prices", "earth.nyiso-real-time-power-prices", "earth.eia-weekly-natural-gas-storage", "earth.gdelt-global-news-events"],
    )


def miso_generation_mix_source():
    return contextualize(
        manifest(
            "earth.miso-generation-fuel-mix", "MISO Energy Generation Fuel Mix",
            "Official MISO current-day generation fuel mix across natural gas, coal, nuclear, wind, solar, battery storage, imports, and other categories, including output shares, operating-day key levels, storage/import states, and market-structure analysis for energy trading.",
            "energy", "https://public-api.misoenergy.org/api/FuelMix/Today", "miso-generation-mix", 300000,
            "#fb923c", 8,
            headers={"user-agent": "Mozilla/5.0", "accept": "application/json"},
            homepage="https://www.misoenergy.org/markets-and-operations/rtdataapis/",
            license_name="MISO public market data",
        ),
        "MISO Midwest generation fleet", 41.878, -87.630, "power-markets", "energy",
        ["power", "electricity", "generation-mix", "natural-gas", "coal", "wind", "solar", "battery-storage", "energy-trading"],
        ["earth.miso-real-time-power-prices", "earth.ercot-real-time-power-prices", "earth.eia-weekly-natural-gas-storage", "earth.gdelt-global-news-events"],
    )


def miso_ancillary_price_source():
    return contextualize(
        manifest(
            "earth.miso-ancillary-service-prices", "MISO Ancillary Service Prices",
            "Official MISO real-time five-minute ancillary-service market clearing prices by reserve zone, including regulation, spinning, supplemental, short-term, ramp-up, and ramp-down reserves with cross-zone scarcity key levels and market-structure analysis for power and gas trading.",
            "energy", "https://public-api.misoenergy.org/api/MarketPricing/GetAncillaryServicesMcp", "miso-ancillary-prices", 300000,
            "#fb923c", 8,
            headers={"user-agent": "Mozilla/5.0", "accept": "application/json"},
            homepage="https://www.misoenergy.org/markets-and-operations/rtdataapis/",
            license_name="MISO public market data",
        ),
        "MISO ancillary services market", 41.878, -87.630, "power-markets", "energy",
        ["power", "electricity", "ancillary-services", "regulation", "spinning-reserve", "supplemental-reserve", "ramping", "natural-gas", "energy-trading"],
        ["earth.miso-real-time-power-prices", "earth.miso-generation-fuel-mix", "earth.spp-real-time-power-prices", "earth.eia-weekly-natural-gas-storage", "earth.gdelt-global-news-events"],
    )


def miso_renewable_generation_source():
    return contextualize(
        manifest(
            "earth.miso-renewable-generation-forecast", "MISO Renewable Generation Forecast",
            "Official MISO hourly actual and forecast wind and solar generation with operating-day output key levels, forecast-error analytics, renewable variability states, and market-structure analysis for power and natural-gas trading.",
            "energy", "https://public-api.misoenergy.org/api/WindSolar/GetCombined", "miso-renewable-generation", 300000,
            "#fb923c", 2,
            headers={"user-agent": "Mozilla/5.0", "accept": "application/json"},
            homepage="https://www.misoenergy.org/markets-and-operations/rtdataapis/",
            license_name="MISO public market data",
        ),
        "MISO renewable generation fleet", 41.878, -87.630, "power-markets", "energy",
        ["power", "electricity", "wind", "solar", "renewables", "forecast-error", "natural-gas", "power-volatility", "energy-trading"],
        ["earth.miso-real-time-power-prices", "earth.miso-generation-fuel-mix", "earth.miso-ancillary-service-prices", "earth.spp-real-time-power-prices", "earth.eia-weekly-natural-gas-storage", "earth.gdelt-global-news-events"],
    )


def isone_fiveminute_lmp_source():
    return contextualize(
        manifest(
            "earth.isone-real-time-power-prices", "ISO-NE Real-Time Power Prices",
            "Official ISO New England preliminary five-minute LMPs for the Internal Hub, eight load zones, and major external interfaces with energy/loss/congestion components, hub basis, cross-location key levels, and market-structure analysis for power-spread trading.",
            "energy", "https://www.iso-ne.com/transform/csv/fiveminlmp/current?type=prelim", "isone-fiveminute-lmp", 300000,
            "#22c55e", 15,
            headers={"accept": "text/csv,*/*"},
            homepage="https://www.iso-ne.com/isoexpress/web/reports/pricing",
            license_name="ISO New England public market data",
        ),
        "ISO-NE power prices", 42.360, -71.060, "power-markets", "energy",
        ["power", "electricity", "lmp", "iso-ne", "new-england", "congestion", "power-spreads", "energy-trading"],
        ["earth.nyiso-real-time-power-prices", "earth.miso-real-time-power-prices", "earth.eia-weekly-natural-gas-storage", "earth.gdelt-global-news-events"],
    )


def isone_single_source_contingency_source():
    return contextualize(
        manifest(
            "earth.isone-single-source-contingency", "ISO-NE Single-Source Contingency Margins",
            "Official ISO New England five-minute single-source contingency monitoring by nuclear plant and external transmission interface, with actual/authorized margins, real-time Phase II flow, operating-day key levels, margin stress states, and market-structure analysis for power-grid-risk trading.",
            "energy", "https://www.iso-ne.com/transform/csv/ssc?start={isone-eastern-date}", "isone-single-source-contingency", 300000,
            "#f97316", 10,
            headers={"accept": "text/csv,*/*"},
            homepage="https://www.iso-ne.com/isoexpress/web/reports/operations",
            license_name="ISO New England public operations data",
        ),
        "ISO-NE contingency interfaces", 42.360, -71.060, "power-markets", "energy",
        ["power", "electricity", "transmission", "contingency", "grid-stress", "iso-ne", "new-england", "energy-trading"],
        ["earth.isone-real-time-power-prices", "earth.nyiso-real-time-power-prices", "earth.miso-real-time-binding-constraints", "earth.eia-weekly-natural-gas-storage", "earth.gdelt-global-news-events"],
    )


def isone_transfer_capability_source():
    return contextualize(
        manifest(
            "earth.isone-total-transfer-capability", "ISO-NE Total Transfer Capability",
            "Official ISO New England hourly total transfer capability for New York, New Brunswick, Cross Sound Cable, Highgate, Phase II, and NECEC interfaces, with directional import/export key levels, operating-day ranges, capability stress states, and market-structure analysis for power-seam trading.",
            "energy", "https://www.iso-ne.com/transform/csv/totaltransfercapability?start={isone-eastern-date}", "isone-transfer-capability", 300000,
            "#0ea5e9", 7,
            headers={"accept": "text/csv,*/*"},
            homepage="https://www.iso-ne.com/isoexpress/web/reports/operations",
            license_name="ISO New England public operations data",
        ),
        "ISO-NE external transfer interfaces", 42.360, -71.060, "power-markets", "energy",
        ["power", "electricity", "transmission", "transfer-capability", "interchange", "iso-ne", "power-spreads", "energy-trading"],
        ["earth.isone-real-time-power-prices", "earth.isone-single-source-contingency", "earth.nyiso-real-time-power-prices", "earth.miso-net-scheduled-interchange", "earth.gdelt-global-news-events"],
    )


def isone_fiveminute_system_load_source():
    return contextualize(
        manifest(
            "earth.isone-real-time-system-load", "ISO-NE Real-Time System Load",
            "Official ISO New England five-minute total, native, asset-related, and estimated-solar-inclusive system load with operating-day key levels, demand momentum, ramp analytics, and market-structure analysis for power and natural-gas trading.",
            "energy", "https://www.iso-ne.com/transform/csv/fiveminutesystemload?start={isone-eastern-date-minus1}&end={isone-eastern-date}", "isone-fiveminute-system-load", 300000,
            "#eab308", 1,
            headers={"accept": "text/csv,*/*"},
            homepage="https://www.iso-ne.com/isoexpress/web/reports/load-and-demand",
            license_name="ISO New England public market data",
        ),
        "ISO-NE system operations", 42.360, -71.060, "power-markets", "energy",
        ["power", "electricity", "load", "demand", "iso-ne", "new-england", "grid-stress", "energy-trading"],
        ["earth.isone-real-time-power-prices", "earth.isone-single-source-contingency", "earth.isone-total-transfer-capability", "earth.eia-weekly-natural-gas-storage", "earth.gdelt-global-news-events"],
    )


def isone_zonal_load_source():
    return contextualize(
        manifest(
            "earth.isone-estimated-zonal-load", "ISO-NE Estimated Zonal Load",
            "Official ISO New England five-minute estimated native load and behind-the-meter solar for all eight load zones, with operating-day key levels, zonal demand shares, momentum, trend states, and market-structure analysis for locational power trading.",
            "energy", "https://www.iso-ne.com/transform/csv/fiveminuteestimatedzonalload?start={isone-eastern-date-minus1}&end={isone-eastern-date}", "isone-zonal-load", 300000,
            "#f59e0b", 8,
            headers={"accept": "text/csv,*/*"},
            homepage="https://www.iso-ne.com/isoexpress/web/reports/load-and-demand",
            license_name="ISO New England public market data",
        ),
        "ISO-NE zonal demand", 42.360, -71.060, "power-markets", "energy",
        ["power", "electricity", "zonal-load", "demand", "iso-ne", "congestion", "grid-stress", "energy-trading"],
        ["earth.isone-real-time-system-load", "earth.isone-real-time-power-prices", "earth.isone-single-source-contingency", "earth.eia-weekly-natural-gas-storage", "earth.gdelt-global-news-events"],
    )


def isone_dayahead_demand_source():
    return contextualize(
        manifest(
            "earth.isone-dayahead-cleared-demand", "ISO-NE Day-Ahead Cleared Demand",
            "Official ISO New England day-ahead hourly cleared demand curve with peak/trough timing, operating-day key levels, hourly ramp analytics, forward demand structure, and market-structure analysis for power and natural-gas trading.",
            "energy", "https://www.iso-ne.com/transform/csv/hourlydayaheaddemand?start={isone-eastern-date}&end={isone-eastern-date-plus1}", "isone-dayahead-demand", 3600000,
            "#84cc16", 1,
            headers={"accept": "text/csv,*/*"},
            homepage="https://www.iso-ne.com/isoexpress/web/reports/load-and-demand",
            license_name="ISO New England public market data",
        ),
        "ISO-NE day-ahead market", 42.360, -71.060, "power-markets", "energy",
        ["power", "electricity", "day-ahead", "cleared-demand", "demand-forecast", "iso-ne", "energy-trading"],
        ["earth.isone-real-time-system-load", "earth.isone-estimated-zonal-load", "earth.isone-real-time-power-prices", "earth.eia-weekly-natural-gas-storage", "earth.gdelt-global-news-events"],
    )


def isone_dayahead_lmp_source():
    return contextualize(
        manifest(
            "earth.isone-dayahead-power-prices", "ISO-NE Day-Ahead Power Prices",
            "Official ISO New England final hourly day-ahead LMPs for the Internal Hub, eight load zones, and major external interfaces with energy/loss/congestion components, hub basis, cross-location key levels, and market-structure analysis for forward power-spread trading.",
            "energy", "https://www.iso-ne.com/transform/csv/hourlylmp/current?type=final&market=da", "isone-dayahead-lmp", 300000,
            "#16a34a", 15,
            headers={"accept": "text/csv,*/*"},
            homepage="https://www.iso-ne.com/isoexpress/web/reports/pricing",
            license_name="ISO New England public market data",
        ),
        "ISO-NE day-ahead power prices", 42.360, -71.060, "power-markets", "energy",
        ["power", "electricity", "day-ahead-lmp", "iso-ne", "new-england", "congestion", "power-spreads", "energy-trading"],
        ["earth.isone-real-time-power-prices", "earth.isone-dayahead-cleared-demand", "earth.isone-real-time-system-load", "earth.eia-weekly-natural-gas-storage", "earth.gdelt-global-news-events"],
    )


def isone_dispatch_fuel_mix_source():
    return contextualize(
        manifest(
            "earth.isone-dispatch-fuel-mix", "ISO-NE Dispatch Fuel Mix",
            "Official ISO New England dispatch fuel mix by fuel category with marginal-fuel status, generation shares, operating-day key levels, hourly output changes, renewable/gas correlation metadata, and market-structure analysis for power and natural-gas trading.",
            "energy", "https://www.iso-ne.com/transform/csv/genfuelmix?start={isone-eastern-date}", "isone-dispatch-fuel-mix", 300000,
            "#f97316", 12,
            headers={"accept": "text/csv,*/*"},
            homepage="https://www.iso-ne.com/isoexpress/web/reports/operations",
            license_name="ISO New England public market data",
        ),
        "ISO-NE generation operations", 42.360, -71.060, "power-markets", "energy",
        ["power", "electricity", "fuel-mix", "natural-gas", "renewables", "generation", "iso-ne", "energy-trading"],
        ["earth.isone-real-time-power-prices", "earth.isone-real-time-system-load", "earth.isone-dayahead-cleared-demand", "earth.eia-weekly-natural-gas-storage", "earth.gdelt-global-news-events"],
    )


def isone_reliability_load_forecast_source():
    return contextualize(
        manifest(
            "earth.isone-reliability-load-forecast", "ISO-NE Reliability Load Forecast",
            "Official ISO New England three-day reliability-region demand forecast with latest-publication selection, peak/trough timing, horizon key levels, ramp analytics, regional system shares, and market-structure analysis for power and natural-gas trading.",
            "energy", "https://www.iso-ne.com/transform/csv/reliabilityregionloadforecast?start={isone-eastern-date}&end={isone-eastern-date-plus2}", "isone-reliability-load-forecast", 3600000,
            "#22c55e", 8,
            headers={"accept": "text/csv,*/*"},
            homepage="https://www.iso-ne.com/isoexpress/web/reports/load-and-demand",
            license_name="ISO New England public market data",
        ),
        "ISO-NE demand forecast", 42.360, -71.060, "power-markets", "energy",
        ["power", "electricity", "demand-forecast", "load-forecast", "iso-ne", "regional-demand", "energy-trading"],
        ["earth.isone-dayahead-cleared-demand", "earth.isone-real-time-system-load", "earth.isone-estimated-zonal-load", "earth.isone-dayahead-power-prices", "earth.eia-weekly-natural-gas-storage"],
    )


def isone_hourly_system_demand_source():
    return contextualize(
        manifest(
            "earth.isone-realtime-hourly-demand", "ISO-NE Real-Time Hourly Demand",
            "Official ISO New England real-time hourly system demand with operating-day peak/trough timing, key levels, hourly ramps, demand structure, and market-structure analysis for power and natural-gas trading.",
            "energy", "https://www.iso-ne.com/transform/csv/hourlysystemdemand?start={isone-eastern-date}&end={isone-eastern-date}", "isone-hourly-system-demand", 3600000,
            "#65a30d", 1,
            headers={"accept": "text/csv,*/*"},
            homepage="https://www.iso-ne.com/isoexpress/web/reports/load-and-demand",
            license_name="ISO New England public market data",
        ),
        "ISO-NE real-time demand", 42.360, -71.060, "power-markets", "energy",
        ["power", "electricity", "real-time-demand", "system-demand", "iso-ne", "energy-trading"],
        ["earth.isone-real-time-system-load", "earth.isone-dayahead-cleared-demand", "earth.isone-reliability-load-forecast", "earth.isone-real-time-power-prices", "earth.eia-weekly-natural-gas-storage"],
    )


def isone_dart_lmp_source():
    return contextualize(
        manifest(
            "earth.isone-dayahead-realtime-spreads", "ISO-NE DA/RT Power Spreads",
            "Official ISO New England hourly day-ahead versus preliminary real-time LMP spreads for hubs, load zones, and interfaces with congestion components, cross-location key levels, spread width, and market-structure analysis for power and virtual trading.",
            "energy", "https://www.iso-ne.com/transform/csv/hourlydartlmp?start={isone-eastern-date-minus1}&end={isone-eastern-date}", "isone-dart-lmp", 300000,
            "#dc2626", 15,
            headers={"accept": "text/csv,*/*"},
            homepage="https://www.iso-ne.com/isoexpress/web/reports/pricing",
            license_name="ISO New England public market data",
        ),
        "ISO-NE DA/RT spreads", 42.360, -71.060, "power-markets", "energy",
        ["power", "electricity", "dart-spread", "day-ahead", "real-time", "congestion", "virtual-trading", "energy-trading"],
        ["earth.isone-dayahead-power-prices", "earth.isone-real-time-power-prices", "earth.isone-dispatch-fuel-mix", "earth.isone-realtime-hourly-demand", "earth.eia-weekly-natural-gas-storage"],
    )


def isone_transmission_outage_source(outage_type, title, slug):
    return contextualize(
        manifest(
            f"earth.isone-{slug}-transmission-outages", title,
            f"Official ISO New England {outage_type} transmission outages aggregated by equipment type with active/emergency/economic/overrun counts, high-voltage concentration, key thresholds, and market-structure analysis for congestion and power-spread trading.",
            "energy", f"https://www.iso-ne.com/transform/csv/outages?outageType={outage_type}&start={{isone-eastern-date}}", "isone-transmission-outages", 3600000,
            "#f59e0b", 12,
            headers={"accept": "text/csv,*/*"},
            homepage="https://www.iso-ne.com/isoexpress/web/reports/operations",
            license_name="ISO New England public market data",
        ),
        "ISO-NE transmission operations", 42.360, -71.060, "power-markets", "energy",
        ["power", "electricity", "transmission-outages", "grid-outages", "congestion", "iso-ne", "energy-trading"],
        ["earth.isone-dayahead-realtime-spreads", "earth.isone-real-time-power-prices", "earth.isone-total-transfer-capability", "earth.isone-single-source-contingency", "earth.gdelt-global-news-events"],
    )


def miso_area_control_error_source():
    return contextualize(
        manifest(
            "earth.miso-area-control-error", "MISO Area Control Error",
            "Official MISO thirty-second area control error telemetry with imbalance magnitude, volatility, zero crossings, analytical key levels, and market-structure analysis for ancillary-service and power-volatility trading.",
            "energy", "https://public-api.misoenergy.org/api/Ace", "miso-area-control-error", 60000,
            "#f43f5e", 1,
            headers={"user-agent": "Mozilla/5.0", "accept": "application/json"},
            homepage="https://www.misoenergy.org/markets-and-operations/rtdataapis/",
            license_name="MISO public market data",
        ),
        "MISO system balancing", 39.978, -86.118, "power-markets", "energy",
        ["power", "electricity", "area-control-error", "imbalance", "ancillary-services", "miso", "power-volatility", "energy-trading"],
        ["earth.miso-real-time-power-prices", "earth.miso-ancillary-service-prices", "earth.miso-real-time-reserve-margin", "earth.miso-real-time-system-load", "earth.miso-real-time-binding-constraints", "earth.miso-generation-outages"],
    )


def miso_regional_transfer_source():
    return contextualize(
        manifest(
            "earth.miso-regional-directional-transfer", "MISO Regional Directional Transfer",
            "Official MISO real-time North/South regional directional transfer flow with directional limits, utilization, headroom, ramp rates, key levels, and market-structure analysis for internal power-congestion and spread trading.",
            "energy", "https://public-api.misoenergy.org/api/RegionalDirectionalTransfer", "miso-regional-transfer", 300000,
            "#8b5cf6", 1,
            headers={"user-agent": "Mozilla/5.0", "accept": "application/json"},
            homepage="https://www.misoenergy.org/markets-and-operations/rtdataapis/",
            license_name="MISO public market data",
        ),
        "MISO North/South transfer interface", 36.5, -89.5, "power-markets", "energy",
        ["power", "electricity", "regional-transfer", "transmission", "congestion", "miso", "power-spreads", "energy-trading"],
        ["earth.miso-real-time-power-prices", "earth.miso-real-time-binding-constraints", "earth.miso-real-time-reserve-margin", "earth.miso-net-scheduled-interchange", "earth.miso-real-time-system-load", "earth.miso-generation-outages"],
    )


def miso_scheduled_interchange_source():
    return contextualize(
        manifest(
            "earth.miso-net-scheduled-interchange", "MISO Net Scheduled Interchange",
            "Official MISO five-minute net scheduled interchange by external market seam and system aggregate, with flow momentum, volatility, zero-crossing, key-level, and market-structure analysis for cross-market power-spread trading.",
            "energy", "https://public-api.misoenergy.org/api/Interchange/GetNsi/FiveMinute", "miso-scheduled-interchange", 300000,
            "#06b6d4", 11,
            headers={"user-agent": "Mozilla/5.0", "accept": "application/json"},
            homepage="https://www.misoenergy.org/markets-and-operations/rtdataapis/",
            license_name="MISO public market data",
        ),
        "MISO scheduled interchange", 39.978, -86.118, "power-markets", "energy",
        ["power", "electricity", "interchange", "tie-lines", "market-seams", "miso", "power-spreads", "energy-trading"],
        ["earth.miso-real-time-power-prices", "earth.miso-real-time-binding-constraints", "earth.miso-real-time-reserve-margin", "earth.miso-real-time-system-load", "earth.spp-real-time-power-prices", "earth.nyiso-real-time-power-prices"],
    )


def miso_generation_outages_source():
    return contextualize(
        manifest(
            "earth.miso-generation-outages", "MISO Generation Outages",
            "Official MISO generation outage volumes for five days before through five days after the current market day, with planned, unplanned, forced, and derated capacity, forward outage ramps, window key levels, and market-structure analysis for power scarcity trading.",
            "energy", "https://public-api.misoenergy.org/api/GenerationOutages/GetGenerationOutagesPlusMinusFiveDays", "miso-generation-outages", 3600000,
            "#dc2626", 1,
            headers={"user-agent": "Mozilla/5.0", "accept": "application/json"},
            homepage="https://www.misoenergy.org/markets-and-operations/rtdataapis/",
            license_name="MISO public market data",
        ),
        "MISO generation outages", 39.978, -86.118, "power-markets", "energy",
        ["power", "electricity", "generation-outages", "capacity", "scarcity", "miso", "power-volatility", "energy-trading"],
        ["earth.miso-real-time-power-prices", "earth.miso-real-time-reserve-margin", "earth.miso-real-time-system-load", "earth.miso-real-time-binding-constraints", "earth.eia-weekly-natural-gas-storage", "earth.gdelt-global-news-events"],
    )


def miso_reserve_margin_source():
    return contextualize(
        manifest(
            "earth.miso-real-time-reserve-margin", "MISO Real-Time Reserve Margin",
            "Official MISO CSAT real-time reserve-margin intelligence for system, North/Central, and South regions with load forecasts, dispatchable capacity, reserve scarcity ratios, operating-day key levels, and market-structure analysis for power volatility trading.",
            "energy", "https://public-api.misoenergy.org/api/CsatRealTimeReserveMargin", "miso-reserve-margin", 300000,
            "#f97316", 3,
            headers={"user-agent": "Mozilla/5.0", "accept": "application/json"},
            homepage="https://www.misoenergy.org/markets-and-operations/rtdataapis/",
            license_name="MISO public market data",
        ),
        "MISO reserve margins", 39.978, -86.118, "power-markets", "energy",
        ["power", "electricity", "reserves", "scarcity", "capacity", "miso", "power-volatility", "energy-trading"],
        ["earth.miso-real-time-power-prices", "earth.miso-real-time-system-load", "earth.miso-real-time-binding-constraints", "earth.miso-ancillary-service-prices", "earth.miso-generation-fuel-mix", "earth.eia-weekly-natural-gas-storage"],
    )


def miso_binding_constraints_source():
    return contextualize(
        manifest(
            "earth.miso-real-time-binding-constraints", "MISO Real-Time Binding Constraints",
            "Official MISO real-time binding transmission constraint intelligence with signed and absolute shadow prices, congestion severity states, constraint rankings, analytical key levels, and market-structure analysis for power-spread and volatility trading.",
            "energy", "https://public-api.misoenergy.org/api/BindingConstraints/RealTime", "miso-binding-constraints", 300000,
            "#ef4444", 1,
            headers={"user-agent": "Mozilla/5.0", "accept": "application/json"},
            homepage="https://www.misoenergy.org/markets-and-operations/rtdataapis/",
            license_name="MISO public market data",
        ),
        "MISO transmission congestion", 39.978, -86.118, "power-markets", "energy",
        ["power", "electricity", "transmission", "congestion", "constraints", "miso", "power-volatility", "energy-trading"],
        ["earth.miso-real-time-power-prices", "earth.miso-real-time-system-load", "earth.miso-generation-fuel-mix", "earth.miso-ancillary-service-prices", "earth.spp-real-time-power-prices", "earth.gdelt-global-news-events"],
    )


def miso_realtime_load_source():
    return contextualize(
        manifest(
            "earth.miso-real-time-system-load", "MISO Real-Time System Load",
            "Official MISO real-time five-minute system electricity demand with operating-day key levels, ramp rates, forecast and cleared-demand comparisons, load scarcity states, and market-structure analysis for power and natural-gas trading.",
            "energy", "https://public-api.misoenergy.org/api/RealTimeTotalLoad", "miso-realtime-load", 300000,
            "#fb923c", 1,
            headers={"user-agent": "Mozilla/5.0", "accept": "application/json"},
            homepage="https://www.misoenergy.org/markets-and-operations/rtdataapis/",
            license_name="MISO public market data",
        ),
        "MISO system electricity demand", 41.878, -87.630, "power-markets", "energy",
        ["power", "electricity", "load", "demand", "miso", "natural-gas", "power-volatility", "energy-trading"],
        ["earth.miso-real-time-power-prices", "earth.miso-renewable-generation-forecast", "earth.miso-generation-fuel-mix", "earth.miso-ancillary-service-prices", "earth.eia-weekly-natural-gas-storage", "earth.gdelt-global-news-events"],
    )


def spp_power_price_source():
    return contextualize(
        manifest(
            "earth.spp-real-time-power-prices", "SPP Energy Hub Prices",
            "Official Southwest Power Pool real-time five-minute hub and seam-interface electricity prices, including loss/congestion/energy components, north-south hub spreads, ERCOT and MISO seam divergence, spatial key levels, and market-structure analysis for Plains power and natural-gas trading.",
            "energy", "https://portal.spp.org/file-browser-api/download/rtbm-lmp-by-location?path=%2FRTBM-LMP-SL-latestInterval.csv", "spp-realtime-prices", 300000,
            "#fb923c", 5,
            headers={"user-agent": "Mozilla/5.0", "accept": "text/csv,*/*"},
            homepage="https://portal.spp.org/pages/rtbm-lmp-by-location",
            license_name="SPP public market data",
        ),
        "SPP Plains electricity market", 35.500, -97.500, "power-markets", "energy",
        ["power", "electricity", "spp", "plains", "hub-price", "ercot-seam", "miso-seam", "wind-congestion", "natural-gas", "energy-trading"],
        ["earth.ercot-real-time-power-prices", "earth.miso-real-time-power-prices", "earth.miso-generation-fuel-mix", "earth.eia-weekly-natural-gas-storage", "earth.gdelt-global-news-events"],
    )


def cboe_daily_options_statistics_source():
    return contextualize(
        manifest(
            "earth.cboe-daily-options-market-statistics", "Cboe Daily Options Market Statistics",
            "Official Cboe daily options market statistics covering total/index/ETF/equity market segments and major index products, including call/put/total volume and open interest, product-level positioning ratios, market-wide put/call ratios, key thresholds, and market-structure analysis.",
            "economic", "https://www.cboe.com/markets/us/options/market-statistics/daily", "cboe-daily-options-statistics", 21600000,
            "#facc15", 60,
            headers={"user-agent": "Mozilla/5.0", "accept": "text/html,application/xhtml+xml,*/*"},
            homepage="https://www.cboe.com/markets/us/options/market-statistics/",
            license_name="Cboe public market statistics",
        ),
        "Cboe Chicago options market", 41.876, -87.632, "options-positioning", "options",
        ["options", "put-call-ratio", "open-interest", "volatility", "positioning"],
        ["earth.options-sp500-spy", "earth.keylevels-sp500", "earth.keylevels-vix", "earth.options-vix"],
    )


def eia_natgas_storage_source():
    return contextualize(
        manifest(
            "earth.eia-weekly-natural-gas-storage", "EIA Weekly Natural Gas Storage",
            "Official EIA Weekly Natural Gas Storage Report observations by Lower-48 and regional storage geography, including current stocks, prior-week/year-ago/five-year-average levels, net injections or withdrawals, implied flows, storage surpluses/deficits, key levels, and market-structure analysis for natural-gas trading correlation.",
            "energy", "https://ir.eia.gov/ngs/wngsr.json", "eia-natural-gas-storage", 21600000,
            "#fb923c", 8,
            headers={"user-agent": "Mozilla/5.0", "accept": "application/json,text/plain,*/*"},
            homepage="https://ir.eia.gov/ngs/ngs.html",
            license_name="US EIA public data",
        ),
        "Lower 48 US natural-gas market", 39.828, -98.579, "energy-storage", "energy-commodity",
        ["natural-gas", "storage", "energy", "inventories", "weather-demand"],
        ["earth.keylevels-natural-gas", "earth.options-natural-gas-ung", "earth.cftc-combined-naturalgas-positioning", "earth.eia-today-energy"],
    )


NEWS_AND_TRADING_SOURCES = [
    manifest(
        "earth.gdelt-global-news-events", "GDELT Global Geolocated News Events",
        "Fifteen-minute GDELT Event Database snapshots covering global news events with action locations, actors, CAMEO event families, tone, mention/article counts, source URLs, and conflict/cooperation scoring for cross-layer trading correlation.",
        "intelligence", "https://data.gdeltproject.org/gdeltv2/lastupdate.txt", "gdelt-events",
        900000, "#fb7185", 1500, homepage="https://www.gdeltproject.org/",
        license_name="GDELT open data",
    ),
    google_news_source(
        "earth.google-news-openai-compute-revenue", "OpenAI Compute Revenue Headlines",
        "OpenAI compute revenue, cloud commitments, Oracle, CoreWeave, Microsoft, and AI data-center financing headlines for the AI-infrastructure credit theme.",
        "economic", "OpenAI revenue compute Oracle CoreWeave Microsoft data centers", "New York financial center", 40.706, -74.011,
        "ai-infrastructure", "technology", ["OpenAI", "revenue", "compute", "Oracle", "CoreWeave", "Microsoft"],
        ["earth.keylevels-oracle", "earth.options-oracle"],
    ),
    google_news_source(
        "earth.google-news-ai-infrastructure-financing", "AI Infrastructure Financing Headlines",
        "AI infrastructure financing, data-center debt, vendor financing, credit stress, and compute-commitment headlines.",
        "economic", "AI infrastructure financing data center debt Oracle CoreWeave OpenAI", "New York financial center", 40.706, -74.011,
        "ai-infrastructure", "credit", ["AI", "infrastructure", "financing", "data-center", "debt"],
        ["earth.options-oracle"],
    ),
    google_news_source(
        "earth.google-news-data-center-power-demand", "Data Center Power Demand Headlines",
        "Data-center electricity demand, grid interconnection, power purchase, and utility capacity headlines correlated with grid and power layers.",
        "economic", "data center power demand electricity grid utilities", "New York financial center", 40.706, -74.011,
        "energy", "utilities", ["data-center", "power", "demand", "electricity", "grid"],
        ["earth.ercot-supply-demand-balance", "earth.wri-power-plants"],
    ),
    google_news_source(
        "earth.google-news-hormuz-tanker-attacks", "Hormuz Tanker Attack Headlines",
        "Hormuz tanker attacks, crude exports, shuttle fleet, maritime insurance, and shipping-security headlines.",
        "intelligence", "Hormuz tanker attacks crude exports shipping", "Strait of Hormuz", 26.566, 56.25,
        "energy-security", "energy-commodity", ["Hormuz", "tanker", "attacks", "crude", "exports", "shipping"],
        ["earth.hormuz-24h-flow-summary", "earth.hormuz-crude-oil-tankers"],
    ),
    google_news_source(
        "earth.google-news-quantum-crypto-bitcoin", "Quantum Cryptography Bitcoin Headlines",
        "Bitcoin, post-quantum cryptography, NSA, CISA, encryption migration, and digital-asset security headlines.",
        "intelligence", "Bitcoin quantum cryptography NSA CISA post-quantum", "Washington security policy center", 38.897, -77.036,
        "crypto-security", "crypto", ["Bitcoin", "quantum", "cryptography", "NSA", "CISA", "post-quantum"],
        ["earth.cftc-bitcoin-positioning"],
    ),
    google_news_source(
        "earth.google-news-regional-bank-credit", "Regional Bank Credit Headlines",
        "Regional-bank deposit costs, commercial real estate credit, and Fed rate sensitivity headlines.",
        "economic", "regional banks deposit costs commercial real estate Fed", "New York financial center", 40.706, -74.011,
        "banking-credit", "financials", ["regional-banks", "deposit-costs", "commercial-real-estate", "Fed"],
        [],
    ),
    google_news_source(
        "earth.google-news-payroll-fed-rate", "Payroll Fed Rate Headlines",
        "Payrolls, jobs report, Federal Reserve rate path, and December decision headlines correlated with rate-market and duration layers.",
        "economic", "payrolls jobs report Federal Reserve rate hike December", "Washington monetary-policy center", 38.897, -77.036,
        "macro-labor", "rates", ["payrolls", "jobs-report", "Federal-Reserve", "rate-hike"],
        ["earth.kalshi-fed-rate-markets", "earth.keylevels-treasury-tlt"],
    ),
    google_news_source(
        "earth.google-news-treasury-yields-debt", "Treasury Yields Debt Headlines",
        "Treasury yields, bond auctions, government debt, and Fed rate headlines correlated with duration layers.",
        "economic", "Treasury yields bond auction government debt Fed rate hike", "Washington monetary-policy center", 38.897, -77.036,
        "rates", "fixed-income", ["Treasury", "yields", "bond-auction", "government-debt"],
        ["earth.keylevels-treasury-tlt"],
    ),
    google_news_source(
        "earth.google-news-nvidia-regulatory-filing", "Nvidia Regulatory Filing Headlines",
        "Nvidia SEC filing, 10-Q delay, export-control, Senate scrutiny, Jensen Huang, and China chip-diversion headlines correlated with semiconductor and AI-infrastructure risk layers.",
        "economic", "Nvidia 10-Q SEC filing export controls Jensen Huang Senate China", "New York financial center", 40.706, -74.011,
        "semiconductors", "technology", ["Nvidia", "10-Q", "SEC-filing", "export-controls", "Senate", "China-chips", "Jensen-Huang"],
        ["earth.sec-nvda-filings", "earth.keylevels-nvidia", "earth.options-nvidia"],
    ),
    google_news_source(
        "earth.google-news-ai-semiconductor-demand", "AI Semiconductor Demand Headlines",
        "AI semiconductor demand, Nvidia, memory capex, and data-center chip headlines correlated with the semiconductor complex.",
        "economic", "AI semiconductor demand Nvidia memory capex data center chips", "New York financial center", 40.706, -74.011,
        "semiconductors", "technology", ["AI", "semiconductor", "Nvidia", "memory", "capex"],
        ["earth.keylevels-micron", "earth.keylevels-broadcom"],
    ),
    google_news_source(
        "earth.google-news-world-markets", "Google News World Markets Headlines",
        "Global world/market news headlines geocoded when cities or countries are explicitly mentioned, with transparent fallback anchoring and correlation metadata.",
        "intelligence", "world news markets economy", "New York financial center", 40.706, -74.011,
        "world-markets", "multi-asset", ["markets", "economy", "geopolitics", "world-news"],
        ["earth.gdelt-global-news-events", "earth.naturalearth-populated-places"],
    ),
    google_news_source(
        "earth.google-news-energy-commodities", "Google News Energy Commodity Headlines",
        "Energy, oil, natural gas, OPEC, power, fuel, and energy-security headlines correlated with shipping, power-plant, weather, conflict, and port layers.",
        "economic", "energy oil natural gas OPEC power fuel energy security", "New York Mercantile Exchange", 40.706, -74.011,
        "energy", "energy-commodity", ["oil", "natural-gas", "OPEC", "power", "fuel"],
        ["earth.digitraffic-ais-vessels", "earth.wri-power-plants", "earth.gdacs-alerts", "earth.gdelt-global-news-events"],
        color="#f97316",
    ),
    google_news_source(
        "earth.google-news-shipping-supply-chain", "Google News Shipping and Supply Chain Headlines",
        "Shipping, ports, freight, logistics, supply-chain disruption, canal, chokepoint, and trade-flow headlines for correlation with AIS, navigation, weather, conflict, and infrastructure layers.",
        "maritime", "shipping ports freight supply chain logistics canal chokepoint trade", "Port of Singapore", 1.264, 103.820,
        "shipping-supply-chain", "logistics", ["shipping", "freight", "ports", "supply-chain", "canal", "logistics"],
        ["earth.digitraffic-ais-vessels", "earth.digitraffic-navigation-aid-faults", "earth.digitraffic-winter-navigation-points", "earth.naturalearth-ports"],
        color="#0ea5e9",
    ),
    google_news_source(
        "earth.google-news-geopolitical-risk", "Google News Geopolitical Risk Headlines",
        "War, sanctions, diplomacy, conflict, elections, trade restrictions, and geopolitical-risk headlines with country/city extraction and GDELT correlation keys.",
        "conflict", "geopolitics conflict sanctions war diplomacy trade restrictions elections", "Brussels diplomatic center", 50.850, 4.351,
        "geopolitical-risk", "macro-political-risk", ["conflict", "sanctions", "war", "diplomacy", "elections", "trade"],
        ["earth.gdelt-global-news-events", "earth.adsb-military-aircraft", "earth.digitraffic-ais-vessels"],
        color="#ef4444",
    ),
    google_news_source(
        "earth.google-news-central-banks-rates", "Google News Central Banks and Rates Headlines",
        "Central bank, inflation, interest-rate, bond, currency, and macroeconomic headlines correlated with index, rates, FX, and commodity key-level layers.",
        "economic", "central bank inflation interest rates Federal Reserve ECB bond yields currency", "Federal Reserve New York", 40.708, -74.008,
        "central-banks-rates", "macro-rates", ["inflation", "interest-rates", "Federal-Reserve", "ECB", "bonds", "currencies"],
        ["earth.google-news-world-markets"],
        color="#a78bfa",
    ),
    google_news_source(
        "earth.google-news-metals-mining", "Google News Metals and Mining Headlines",
        "Gold, silver, copper, lithium, mining, critical-minerals, and resource-supply headlines correlated with USGS mineral sites and commodity key levels.",
        "economic", "mining gold silver copper lithium critical minerals resources", "London Metal Exchange", 51.513, -0.090,
        "metals-mining", "metals-commodity", ["gold", "silver", "copper", "lithium", "mining", "critical-minerals"],
        ["earth.usgs-mrds-mineral-sites", "earth.google-news-energy-commodities"],
        color="#eab308",
    ),
    google_news_source(
        "earth.google-news-agriculture-food", "Google News Agriculture and Food Headlines",
        "Wheat, corn, soybean, food-price, fertilizer, harvest, drought, and agricultural-trade headlines correlated with weather, disaster, shipping, and commodity key-level layers.",
        "economic", "agriculture wheat corn soybeans food prices fertilizer harvest drought", "Chicago Board of Trade", 41.878, -87.632,
        "agriculture-food", "agricultural-commodity", ["wheat", "corn", "soybeans", "food", "fertilizer", "drought"],
        ["earth.gdacs-alerts", "earth.noaa-nws-active-alerts", "earth.google-news-shipping-supply-chain"],
        color="#84cc16",
    ),
    google_news_source(
        "earth.google-news-semiconductor-technology", "Google News Semiconductor and Technology Supply Headlines",
        "Semiconductor, chip fabrication, AI hardware, technology export-control, Taiwan, Nvidia, and TSMC headlines relevant to technology equities and supply-chain risk.",
        "economic", "semiconductor chips TSMC Nvidia AI hardware export controls Taiwan technology supply", "Hsinchu technology corridor", 24.803, 120.968,
        "semiconductors", "technology-equity", ["semiconductors", "chips", "TSMC", "Nvidia", "export-controls", "AI"],
        ["earth.google-news-geopolitical-risk", "earth.google-news-shipping-supply-chain"],
        color="#38bdf8",
    ),
    google_news_source(
        "earth.google-news-aviation-transport", "Google News Aviation and Transport Headlines",
        "Airline, airport, aviation-safety, aircraft-manufacturing, and transport-disruption headlines correlated with live aircraft, airport, weather, and logistics layers.",
        "aviation", "aviation airlines airports aircraft transport disruption Boeing Airbus", "Atlanta aviation hub", 33.640, -84.427,
        "aviation-transport", "transportation", ["aviation", "airlines", "airports", "aircraft", "transport"],
        ["earth.opensky-aircraft", "earth.adsb-military-aircraft", "earth.ourairports-airports", "earth.aviationweather-metar"],
        color="#60a5fa",
    ),
    google_news_source(
        "earth.google-news-cyber-infrastructure", "Google News Cyber and Infrastructure Risk Headlines",
        "Cyberattack, ransomware, grid, pipeline, cable, cloud, satellite, and critical-infrastructure disruption headlines correlated with infrastructure and cyber measurement layers.",
        "cyber", "cyberattack ransomware infrastructure grid pipeline cable cloud satellite disruption", "Washington infrastructure policy center", 38.907, -77.037,
        "cyber-infrastructure", "critical-infrastructure", ["cyberattack", "ransomware", "grid", "pipeline", "cable", "infrastructure"],
        ["earth.peeringdb-facilities", "earth.ripe-atlas-probes", "earth.submarinecable-landing-points", "earth.wri-power-plants"],
        color="#10b981",
    ),
    google_news_source(
        "earth.google-news-climate-commodity-risk", "Google News Climate and Commodity Risk Headlines",
        "Extreme weather, drought, flood, wildfire, crop, energy-demand, and climate-disruption headlines correlated with disaster, weather, agriculture, energy, and shipping layers.",
        "natural-disaster", "extreme weather drought flood wildfire crop energy demand climate disruption commodities", "Geneva climate and risk center", 46.204, 6.143,
        "climate-commodity-risk", "weather-commodity-risk", ["drought", "flood", "wildfire", "crops", "energy-demand", "climate"],
        ["earth.gdacs-alerts", "earth.nasa-eonet-events", "earth.noaa-nws-active-alerts", "earth.smithsonian-volcanic-activity"],
        color="#f97316",
    ),
    google_news_source(
        "earth.google-news-africa-markets", "Google News Africa Market Headlines",
        "African markets, commodities, politics, infrastructure, conflict, and development headlines with place extraction for regional trading-risk correlation.",
        "economic", "Africa economy markets commodities politics infrastructure conflict", "Johannesburg financial center", -26.204, 28.047,
        "africa-markets", "regional-multi-asset", ["Africa", "commodities", "infrastructure", "conflict", "markets"],
        ["earth.gdelt-global-news-events", "earth.usgs-mrds-mineral-sites"],
    ),
    google_news_source(
        "earth.google-news-middle-east-energy", "Google News Middle East Energy and Risk Headlines",
        "Middle East energy, conflict, shipping-chokepoint, oil, gas, sanctions, and security headlines correlated with maritime, energy, GDELT, and military-activity layers.",
        "conflict", "Middle East oil gas conflict sanctions shipping security Strait of Hormuz Red Sea", "Dubai financial and energy center", 25.204, 55.270,
        "middle-east-energy", "energy-political-risk", ["Middle-East", "oil", "gas", "Red-Sea", "Hormuz", "sanctions"],
        ["earth.gdelt-global-news-events", "earth.google-news-energy-commodities", "earth.google-news-shipping-supply-chain"],
        color="#f97316",
    ),
    google_news_source(
        "earth.google-news-europe-markets", "Google News Europe Market Headlines",
        "European markets, energy, policy, defense, trade, supply-chain, and macroeconomic headlines with city/country geocoding for cross-asset correlation.",
        "economic", "Europe markets economy energy policy defense trade supply chain ECB", "Frankfurt financial center", 50.110, 8.682,
        "europe-markets", "regional-multi-asset", ["Europe", "ECB", "energy", "defense", "trade"],
        ["earth.gdelt-global-news-events", "earth.digitraffic-ais-vessels", "earth.digitraffic-road-traffic-messages"],
    ),
    google_news_source(
        "earth.google-news-asia-pacific-markets", "Google News Asia-Pacific Market Headlines",
        "Asia-Pacific markets, China, Japan, Korea, Taiwan, trade, shipping, semiconductors, and commodity-demand headlines.",
        "economic", "Asia Pacific markets China Japan Korea Taiwan trade shipping semiconductors commodities", "Tokyo financial center", 35.682, 139.769,
        "asia-pacific-markets", "regional-multi-asset", ["Asia", "China", "Japan", "Taiwan", "semiconductors", "trade"],
        ["earth.gdelt-global-news-events", "earth.google-news-semiconductor-technology", "earth.google-news-shipping-supply-chain"],
    ),
    google_news_source(
        "earth.google-news-latin-america-commodities", "Google News Latin America Commodity Headlines",
        "Latin American markets, mining, agriculture, energy, politics, logistics, and commodity-export headlines correlated with mineral sites, crops, and shipping.",
        "economic", "Latin America markets mining agriculture energy politics logistics commodities Brazil Argentina Chile Peru", "São Paulo financial center", -23.550, -46.633,
        "latin-america-commodities", "regional-commodity", ["Latin-America", "mining", "agriculture", "energy", "Brazil", "Chile"],
        ["earth.usgs-mrds-mineral-sites", "earth.google-news-agriculture-food", "earth.google-news-metals-mining"],
        color="#84cc16",
    ),
    google_news_source(
        "earth.google-news-russia-ukraine-war", "Google News Russia-Ukraine War Headlines",
        "Russia-Ukraine war, sanctions, grain, energy, Black Sea shipping, military, and reconstruction headlines correlated with conflict, commodity, shipping, and military-aircraft layers.",
        "conflict", "Russia Ukraine war sanctions grain energy Black Sea shipping military", "Kyiv", 50.450, 30.523,
        "russia-ukraine-war", "conflict-commodity-risk", ["Russia", "Ukraine", "grain", "Black-Sea", "sanctions", "energy"],
        ["earth.gdelt-global-news-events", "earth.adsb-military-aircraft", "earth.google-news-agriculture-food", "earth.google-news-energy-commodities"],
        color="#ef4444",
    ),
    google_news_source(
        "earth.google-news-arctic-shipping-energy", "Google News Arctic Shipping and Energy Headlines",
        "Arctic shipping, icebreaker, energy, minerals, defense, and climate headlines correlated with Baltic winter navigation, maritime, energy, and geopolitical layers.",
        "maritime", "Arctic shipping icebreaker energy minerals defense climate Northern Sea Route", "Tromsø Arctic gateway", 69.649, 18.956,
        "arctic-shipping-energy", "arctic-logistics-energy", ["Arctic", "icebreaker", "Northern-Sea-Route", "energy", "minerals"],
        ["earth.digitraffic-winter-navigation-points", "earth.digitraffic-navigation-aid-faults", "earth.gdelt-global-news-events"],
        color="#67e8f9",
    ),
]

YAHOO_NEWS_SOURCES = [
    yahoo_news_source(
        "earth.yahoo-news-us-equities", "Yahoo Finance US Equity Market News",
        "Yahoo Finance headlines tied to SPY and broad US equity-market coverage, anchored transparently to the New York financial center.",
        "SPY", "New York financial center", 40.706, -74.011, "us-equities", "equity-index",
        ["stocks", "SPY", "earnings", "risk-sentiment"], ["earth.google-news-central-banks-rates"],
    ),
    yahoo_news_source(
        "earth.yahoo-news-crude-oil", "Yahoo Finance Crude Oil News",
        "Yahoo Finance crude-oil futures headlines correlated with shipping, energy, conflict, and key-level layers.",
        "CL=F", "New York Mercantile Exchange", 40.706, -74.011, "crude-oil", "energy-commodity",
        ["crude-oil", "WTI", "energy", "OPEC"], ["earth.google-news-energy-commodities", "earth.digitraffic-ais-vessels"],
    ),
    yahoo_news_source(
        "earth.yahoo-news-gold", "Yahoo Finance Gold News",
        "Yahoo Finance gold futures headlines correlated with metals/mining news, rates, currencies, and mineral-resource layers.",
        "GC=F", "New York Mercantile Exchange", 40.706, -74.011, "gold", "metals-commodity",
        ["gold", "metals", "rates", "dollar"], ["earth.google-news-metals-mining", "earth.usgs-mrds-mineral-sites"],
    ),
    yahoo_news_source(
        "earth.yahoo-news-wheat", "Yahoo Finance Wheat News",
        "Yahoo Finance wheat futures headlines correlated with agriculture, weather, conflict, logistics, and shipping layers.",
        "ZW=F", "Chicago Board of Trade", 41.878, -87.632, "wheat", "agricultural-commodity",
        ["wheat", "grain", "crops", "Black-Sea"], ["earth.google-news-agriculture-food", "earth.google-news-russia-ukraine-war"],
    ),
    yahoo_news_source(
        "earth.yahoo-news-bitcoin", "Yahoo Finance Bitcoin News",
        "Yahoo Finance Bitcoin headlines correlated with macro liquidity, risk sentiment, regulation, and cyber/infrastructure news.",
        "BTC-USD", "New York financial center", 40.706, -74.011, "bitcoin", "crypto",
        ["Bitcoin", "crypto", "liquidity", "regulation"], ["earth.google-news-central-banks-rates", "earth.google-news-cyber-infrastructure"],
    ),
]

CHART_LEVEL_SPECS = [
    ("earth.keylevels-wti-crude", "WTI Crude Oil Key Levels", "CL=F", "energy-commodity", "New York Mercantile Exchange", 40.706, -74.011, ["crude-oil", "WTI", "energy"], ["earth.google-news-energy-commodities", "earth.yahoo-news-crude-oil", "earth.digitraffic-ais-vessels"]),
    ("earth.keylevels-brent-crude", "Brent Crude Oil Key Levels", "BZ=F", "energy-commodity", "London energy market", 51.507, -0.128, ["Brent", "crude-oil", "energy"], ["earth.google-news-energy-commodities", "earth.google-news-middle-east-energy"]),
    ("earth.keylevels-natural-gas", "Natural Gas Key Levels", "NG=F", "energy-commodity", "Henry Hub Louisiana", 29.888, -91.990, ["natural-gas", "LNG", "energy"], ["earth.google-news-energy-commodities", "earth.wri-power-plants"]),
    ("earth.keylevels-gold", "Gold Key Levels", "GC=F", "metals-commodity", "New York Mercantile Exchange", 40.706, -74.011, ["gold", "metals", "real-rates"], ["earth.yahoo-news-gold", "earth.google-news-metals-mining"]),
    ("earth.keylevels-silver", "Silver Key Levels", "SI=F", "metals-commodity", "New York Mercantile Exchange", 40.706, -74.011, ["silver", "metals", "industrial-demand"], ["earth.google-news-metals-mining"]),
    ("earth.keylevels-copper", "Copper Key Levels", "HG=F", "metals-commodity", "New York Mercantile Exchange", 40.706, -74.011, ["copper", "China-demand", "mining"], ["earth.usgs-mrds-mineral-sites", "earth.google-news-metals-mining"]),
    ("earth.keylevels-wheat", "Wheat Key Levels", "ZW=F", "agricultural-commodity", "Chicago Board of Trade", 41.878, -87.632, ["wheat", "grain", "Black-Sea"], ["earth.yahoo-news-wheat", "earth.google-news-agriculture-food"]),
    ("earth.keylevels-corn", "Corn Key Levels", "ZC=F", "agricultural-commodity", "Chicago Board of Trade", 41.878, -87.632, ["corn", "grain", "ethanol"], ["earth.google-news-agriculture-food"]),
    ("earth.keylevels-soybeans", "Soybean Key Levels", "ZS=F", "agricultural-commodity", "Chicago Board of Trade", 41.878, -87.632, ["soybeans", "oilseeds", "China-demand"], ["earth.google-news-agriculture-food"]),
    ("earth.keylevels-sp500", "S&P 500 Key Levels", "^GSPC", "equity-index", "New York financial center", 40.706, -74.011, ["stocks", "risk-sentiment", "earnings"], ["earth.yahoo-news-us-equities", "earth.google-news-central-banks-rates"]),
    ("earth.keylevels-nasdaq", "Nasdaq Composite Key Levels", "^IXIC", "equity-index", "New York financial center", 40.706, -74.011, ["technology", "stocks", "semiconductors"], ["earth.google-news-semiconductor-technology"]),
    ("earth.keylevels-vix", "VIX Volatility Key Levels", "^VIX", "volatility-index", "Chicago Board Options Exchange", 41.876, -87.632, ["volatility", "options", "risk-sentiment"], ["earth.options-sp500-spy", "earth.google-news-central-banks-rates"]),
    ("earth.keylevels-us-10y", "US 10-Year Yield Key Levels", "^TNX", "rates", "Federal Reserve New York", 40.708, -74.008, ["Treasuries", "interest-rates", "inflation"], ["earth.google-news-central-banks-rates"]),
    ("earth.keylevels-euro-usd", "Euro/US Dollar Key Levels", "EURUSD=X", "fx", "London foreign-exchange market", 51.507, -0.128, ["euro", "dollar", "ECB", "Federal-Reserve"], ["earth.google-news-central-banks-rates", "earth.google-news-europe-markets"]),
    ("earth.keylevels-dollar-yen", "US Dollar/Yen Key Levels", "JPY=X", "fx", "Tokyo foreign-exchange market", 35.682, 139.769, ["yen", "dollar", "Bank-of-Japan", "rates"], ["earth.google-news-asia-pacific-markets", "earth.google-news-central-banks-rates"]),
    ("earth.keylevels-bitcoin", "Bitcoin Key Levels", "BTC-USD", "crypto", "New York financial center", 40.706, -74.011, ["Bitcoin", "crypto", "liquidity"], ["earth.yahoo-news-bitcoin", "earth.google-news-cyber-infrastructure"]),
    ("earth.keylevels-treasury-tlt", "TLT Treasury Bond Key Levels", "TLT", "rates", "New York financial center", 40.706, -74.011, ['Treasuries', 'interest-rates', 'key-levels'], ['earth.options-treasury-tlt', 'earth.cftc-treasury-10y-positioning']),
    ("earth.keylevels-corporate-lqd", "LQD Corporate Bond Key Levels", "LQD", "credit", "New York financial center", 40.706, -74.011, ['investment-grade', 'credit', 'key-levels'], ['earth.options-corporate-lqd', 'earth.cftc-investmentgrade-credit-positioning']),
    ("earth.keylevels-highyield-hyg", "HYG High-Yield Bond Key Levels", "HYG", "credit", "New York financial center", 40.706, -74.011, ['high-yield', 'credit', 'key-levels'], ['earth.options-highyield-hyg', 'earth.fred-bamlh0a0hym2']),
    ("earth.keylevels-emerging-eem", "EEM Emerging Markets Key Levels", "EEM", "equity-index", "New York financial center", 40.706, -74.011, ['emerging-markets', 'stocks', 'key-levels'], ['earth.options-emerging-eem', 'earth.cftc-emergingmarkets-positioning']),
    ("earth.keylevels-developed-efa", "EFA Developed Markets Key Levels", "EFA", "equity-index", "New York financial center", 40.706, -74.011, ['developed-markets', 'stocks', 'key-levels'], ['earth.options-developed-efa', 'earth.cftc-eafe-positioning']),
    ("earth.keylevels-china-fxi", "FXI China Large-Cap Key Levels", "FXI", "equity-index", "New York financial center", 40.706, -74.011, ['China', 'stocks', 'key-levels'], ['earth.options-china-fxi', 'earth.scmp-china-news']),
    ("earth.keylevels-brazil-ewz", "EWZ Brazil Key Levels", "EWZ", "equity-index", "New York financial center", 40.706, -74.011, ['Brazil', 'stocks', 'key-levels'], ['earth.options-brazil-ewz', 'earth.cftc-brazilian-real-positioning']),
    ("earth.keylevels-japan-ewj", "EWJ Japan Key Levels", "EWJ", "equity-index", "New York financial center", 40.706, -74.011, ['Japan', 'stocks', 'yen', 'key-levels'], ['earth.options-japan-ewj', 'earth.keylevels-dollar-yen']),
    ("earth.keylevels-oil-services-oih", "OIH Oil Services Key Levels", "OIH", "energy-equity", "New York financial center", 40.706, -74.011, ['oil-services', 'energy', 'key-levels'], ['earth.options-oil-services-oih', 'earth.keylevels-wti-crude']),
    ("earth.keylevels-oil-exploration-xop", "XOP Oil Exploration Key Levels", "XOP", "energy-equity", "New York financial center", 40.706, -74.011, ['oil-exploration', 'energy', 'key-levels'], ['earth.options-oil-exploration-xop', 'earth.keylevels-wti-crude']),
    ("earth.keylevels-utilities-xlu", "XLU Utilities Key Levels", "XLU", "utilities-equity", "New York financial center", 40.706, -74.011, ['utilities', 'power', 'key-levels'], ['earth.options-utilities-xlu', 'earth.cftc-sp-utilities-positioning']),
    ("earth.keylevels-staples-xlp", "XLP Consumer Staples Key Levels", "XLP", "consumer-equity", "New York financial center", 40.706, -74.011, ['consumer-staples', 'inflation', 'key-levels'], ['earth.options-staples-xlp', 'earth.fred-cpiaucsl']),
    ("earth.keylevels-healthcare-xlv", "XLV Healthcare Key Levels", "XLV", "healthcare-equity", "New York financial center", 40.706, -74.011, ['healthcare', 'pharmaceuticals', 'key-levels'], ['earth.options-healthcare-xlv', 'earth.cftc-sp-healthcare-positioning']),
    ("earth.keylevels-semiconductor-smh", "SMH Semiconductor Key Levels", "SMH", "technology-equity", "New York financial center", 40.706, -74.011, ['semiconductors', 'technology', 'key-levels'], ['earth.options-semiconductor-smh', 'earth.options-semiconductor-soxx']),
    ("earth.keylevels-biotech-xbi", "XBI Biotech Key Levels", "XBI", "healthcare-equity", "New York financial center", 40.706, -74.011, ['biotech', 'healthcare', 'key-levels'], ['earth.options-biotech-xbi', 'earth.options-healthcare-xlv']),
    ("earth.keylevels-regional-banks-kre", "KRE Regional Bank Key Levels", "KRE", "financial-equity", "New York financial center", 40.706, -74.011, ['regional-banks', 'credit', 'key-levels'], ['earth.options-regional-banks-kre', 'earth.cftc-sp-financial-positioning']),
    ("earth.keylevels-nvidia", "NVDA Key Levels", "NVDA", "single-stock", "New York financial center", 40.706, -74.011, ['NVIDIA', 'semiconductors', 'AI', 'key-levels'], ['earth.options-nvidia', 'earth.keylevels-semiconductor-smh']),
    ("earth.keylevels-apple", "AAPL Key Levels", "AAPL", "single-stock", "New York financial center", 40.706, -74.011, ['Apple', 'technology', 'key-levels'], ['earth.options-apple', 'earth.keylevels-nasdaq']),
    ("earth.keylevels-microsoft", "MSFT Key Levels", "MSFT", "single-stock", "New York financial center", 40.706, -74.011, ['Microsoft', 'technology', 'AI', 'key-levels'], ['earth.options-microsoft', 'earth.keylevels-nasdaq']),
    ("earth.keylevels-amazon", "AMZN Key Levels", "AMZN", "single-stock", "New York financial center", 40.706, -74.011, ['Amazon', 'e-commerce', 'cloud', 'key-levels'], ['earth.options-amazon', 'earth.freightwaves-logistics-news']),
    ("earth.keylevels-meta", "META Key Levels", "META", "single-stock", "New York financial center", 40.706, -74.011, ['Meta', 'technology', 'advertising', 'key-levels'], ['earth.options-meta', 'earth.keylevels-nasdaq']),
    ("earth.keylevels-alphabet", "GOOGL Key Levels", "GOOGL", "single-stock", "New York financial center", 40.706, -74.011, ['Alphabet', 'Google', 'technology', 'key-levels'], ['earth.options-alphabet', 'earth.keylevels-nasdaq']),
    ("earth.keylevels-tesla", "TSLA Key Levels", "TSLA", "single-stock", "New York financial center", 40.706, -74.011, ['Tesla', 'electric-vehicles', 'key-levels'], ['earth.options-tesla', 'earth.keylevels-nasdaq']),
    ("earth.keylevels-amd", "AMD Key Levels", "AMD", "single-stock", "New York financial center", 40.706, -74.011, ['AMD', 'semiconductors', 'key-levels'], ['earth.options-amd', 'earth.keylevels-semiconductor-smh']),
    ("earth.keylevels-jpmorgan", "JPM Key Levels", "JPM", "single-stock", "New York financial center", 40.706, -74.011, ['JPMorgan', 'banks', 'credit', 'key-levels'], ['earth.options-jpmorgan', 'earth.cftc-sp-financial-positioning']),
    ("earth.keylevels-exxon", "XOM Key Levels", "XOM", "single-stock", "New York financial center", 40.706, -74.011, ['Exxon', 'oil', 'energy', 'key-levels'], ['earth.options-exxon', 'earth.keylevels-wti-crude']),
    ("earth.keylevels-energy-xle", "XLE Energy Sector Key Levels", "XLE", "energy-equity", "New York financial center", 40.706, -74.011, ['energy-stocks','oil','key-levels'], ['earth.options-energy-xle','earth.keylevels-sp500']),
    ("earth.keylevels-financial-xlf", "XLF Financial Sector Key Levels", "XLF", "financial-equity", "New York financial center", 40.706, -74.011, ['banks','rates','credit','key-levels'], ['earth.options-financial-xlf','earth.keylevels-sp500']),
    ("earth.keylevels-technology-xlk", "XLK Technology Sector Key Levels", "XLK", "technology-equity", "New York financial center", 40.706, -74.011, ['technology','semiconductors','AI','key-levels'], ['earth.options-technology-xlk','earth.keylevels-sp500']),
    ("earth.keylevels-broadcom", "AVGO Broadcom Key Levels", "AVGO", "single-stock", "Palo Alto technology center", 37.441, -122.143, ['Broadcom','semiconductors','AI','networking','key-levels'], ['earth.options-broadcom','earth.keylevels-sp500']),
    ("earth.keylevels-chevron", "CVX Chevron Key Levels", "CVX", "single-stock", "Houston energy center", 29.760, -95.369, ['Chevron','oil','energy','key-levels'], ['earth.options-chevron','earth.keylevels-sp500']),
    ("earth.keylevels-coinbase", "COIN Coinbase Key Levels", "COIN", "single-stock", "San Francisco financial center", 37.774, -122.419, ['Coinbase','crypto','Bitcoin','key-levels'], ['earth.options-coinbase','earth.keylevels-sp500']),
    ("earth.keylevels-microstrategy", "MSTR MicroStrategy Key Levels", "MSTR", "single-stock", "Tysons technology center", 38.918, -77.231, ['MicroStrategy','Bitcoin','crypto','key-levels'], ['earth.options-microstrategy','earth.keylevels-sp500']),
    ("earth.keylevels-industrials-xli", "XLI Industrial Sector Key Levels", "XLI", "industrial-equity", "New York financial center", 40.706, -74.011, ['industrials','infrastructure','manufacturing','key-levels'], ['earth.options-industrials-xli']),
    ("earth.keylevels-discretionary-xly", "XLY Consumer Discretionary Key Levels", "XLY", "consumer-equity", "New York financial center", 40.706, -74.011, ['consumer-discretionary','retail','consumer-demand','key-levels'], ['earth.options-discretionary-xly']),
    ("earth.keylevels-communication-xlc", "XLC Communication Services Key Levels", "XLC", "technology-equity", "New York financial center", 40.706, -74.011, ['communication-services','advertising','media','key-levels'], ['earth.options-communication-xlc']),
    ("earth.keylevels-materials-xlb", "XLB Materials Sector Key Levels", "XLB", "materials-equity", "New York financial center", 40.706, -74.011, ['materials','chemicals','metals','construction','key-levels'], ['earth.options-materials-xlb']),
    ("earth.keylevels-realestate-xlre", "XLRE Real Estate Sector Key Levels", "XLRE", "realestate-equity", "New York financial center", 40.706, -74.011, ['real-estate','REITs','rates','property','key-levels'], ['earth.options-realestate-xlre']),
    ("earth.keylevels-goldminers-gdx", "GDX Gold Miners Key Levels", "GDX", "metals-equity", "New York financial center", 40.706, -74.011, ['gold-miners','gold','mining','key-levels'], ['earth.options-goldminers-gdx']),
    ("earth.keylevels-silverminers-sil", "SIL Silver Miners Key Levels", "SIL", "metals-equity", "New York financial center", 40.706, -74.011, ['silver-miners','silver','mining','key-levels'], ['earth.options-silverminers-sil']),
    ("earth.keylevels-uranium-ura", "URA Uranium Key Levels", "URA", "energy-equity", "New York financial center", 40.706, -74.011, ['uranium','nuclear','energy-security','mining','key-levels'], ['earth.options-uranium-ura']),
    ("earth.keylevels-copperminers-copx", "COPX Copper Miners Key Levels", "COPX", "metals-equity", "New York financial center", 40.706, -74.011, ['copper-miners','copper','mining','electrification','key-levels'], ['earth.options-copperminers-copx']),
    ("earth.keylevels-bitcoin-ibit", "IBIT Bitcoin ETF Key Levels", "IBIT", "crypto", "New York financial center", 40.706, -74.011, ['Bitcoin','crypto-ETF','liquidity','key-levels'], ['earth.options-bitcoin-ibit']),
    ("earth.keylevels-ethereum-etha", "ETHA Ethereum ETF Key Levels", "ETHA", "crypto", "New York financial center", 40.706, -74.011, ['Ethereum','crypto-ETF','liquidity','key-levels'], ['earth.options-ethereum-etha']),
    ("earth.keylevels-euro-fxe", "FXE Euro Currency Key Levels", "FXE", "fx", "New York financial center", 40.706, -74.011, ['euro','dollar','currency-ETF','key-levels'], ['earth.options-euro-fxe']),
    ("earth.keylevels-yen-fxy", "FXY Japanese Yen Currency Key Levels", "FXY", "fx", "New York financial center", 40.706, -74.011, ['yen','dollar','currency-ETF','key-levels'], ['earth.options-yen-fxy']),
    ("earth.keylevels-palantir", "PLTR Palantir Key Levels", "PLTR", "single-stock", "Denver technology center", 39.739, -104.990, ['Palantir','AI','defense-technology','software','key-levels'], ['earth.options-palantir']),
    ("earth.keylevels-netflix", "NFLX Netflix Key Levels", "NFLX", "single-stock", "Los Gatos technology center", 37.235, -121.962, ['Netflix','streaming','advertising','consumer','key-levels'], ['earth.options-netflix']),
    ("earth.keylevels-oracle", "ORCL Oracle Key Levels", "ORCL", "single-stock", "Austin technology center", 30.267, -97.743, ['Oracle','cloud','enterprise-software','AI','key-levels'], ['earth.options-oracle']),
    ("earth.keylevels-micron", "MU Micron Key Levels", "MU", "single-stock", "Boise technology center", 43.615, -116.202, ['Micron','memory','semiconductors','AI','key-levels'], ['earth.options-micron']),
    ("earth.keylevels-robinhood", "HOOD Robinhood Key Levels", "HOOD", "single-stock", "Menlo Park technology center", 37.453, -122.181, ['Robinhood','retail-trading','crypto','brokerage','key-levels'], ['earth.options-robinhood']),
    ("earth.keylevels-dowjones", "Dow Jones Industrial Average Key Levels", "^DJI", "equity-index", "New York financial center", 40.706, -74.011, ['Dow', 'stocks', 'blue-chips', 'key-levels'], ['earth.keylevels-sp500', 'earth.options-dow-dia']),
    ("earth.keylevels-russell2000", "Russell 2000 Key Levels", "^RUT", "equity-index", "New York financial center", 40.706, -74.011, ['small-caps', 'stocks', 'risk-sentiment', 'key-levels'], ['earth.keylevels-sp500', 'earth.options-russell-iwm']),
    ("earth.keylevels-nasdaq100", "Nasdaq 100 Key Levels", "^NDX", "equity-index", "New York financial center", 40.706, -74.011, ['technology', 'stocks', 'semiconductors', 'key-levels'], ['earth.keylevels-nasdaq', 'earth.options-nasdaq-qqq']),
    ("earth.keylevels-semiconductor-index", "PHLX Semiconductor Index Key Levels", "^SOX", "equity-index", "Philadelphia exchange center", 39.952, -75.165, ['semiconductors', 'technology', 'AI', 'key-levels'], ['earth.keylevels-semiconductor-smh', 'earth.options-semiconductor-soxx']),
    ("earth.keylevels-ftse100", "FTSE 100 Key Levels", "^FTSE", "equity-index", "London financial center", 51.507, -0.128, ['UK', 'stocks', 'Europe', 'key-levels'], ['earth.cityam-uk-markets', 'earth.keylevels-developed-efa']),
    ("earth.keylevels-dax", "German DAX Key Levels", "^GDAXI", "equity-index", "Frankfurt financial center", 50.110, 8.682, ['Germany', 'stocks', 'Europe', 'industrial-policy', 'key-levels'], ['earth.economist-europe-news', 'earth.keylevels-developed-efa']),
    ("earth.keylevels-nikkei225", "Nikkei 225 Key Levels", "^N225", "equity-index", "Tokyo financial center", 35.682, 139.769, ['Japan', 'stocks', 'yen', 'key-levels'], ['earth.nikkei-business-news', 'earth.keylevels-dollar-yen']),
    ("earth.keylevels-hangseng", "Hang Seng Index Key Levels", "^HSI", "equity-index", "Hong Kong financial center", 22.319, 114.169, ['Hong-Kong', 'China', 'stocks', 'key-levels'], ['earth.scmp-business-news', 'earth.keylevels-china-fxi']),
    ("earth.keylevels-eurostoxx50", "Euro Stoxx 50 Key Levels", "^STOXX50E", "equity-index", "Frankfurt financial center", 50.110, 8.682, ['Europe', 'stocks', 'euro', 'key-levels'], ['earth.economist-europe-news', 'earth.keylevels-euro-usd']),
    ("earth.keylevels-asx200", "Australia ASX 200 Key Levels", "^AXJO", "equity-index", "Sydney financial center", -33.868, 151.209, ['Australia', 'stocks', 'mining', 'key-levels'], ['earth.abc-australia-business', 'earth.rba-media-releases']),
    ("earth.keylevels-gbpusd", "British Pound/US Dollar Key Levels", "GBPUSD=X", "fx", "London foreign-exchange market", 51.507, -0.128, ['sterling', 'dollar', 'Bank-of-England', 'key-levels'], ['earth.boe-statistics', 'earth.keylevels-euro-usd']),
    ("earth.keylevels-audusd", "Australian Dollar/US Dollar Key Levels", "AUDUSD=X", "fx", "Sydney foreign-exchange market", -33.868, 151.209, ['Australian-dollar', 'dollar', 'commodities', 'key-levels'], ['earth.rba-media-releases', 'earth.abc-australia-business']),
    ("earth.keylevels-usdcad", "US Dollar/Canadian Dollar Key Levels", "USDCAD=X", "fx", "Toronto foreign-exchange market", 43.653, -79.383, ['Canadian-dollar', 'dollar', 'oil', 'key-levels'], ['earth.bank-of-canada-press', 'earth.cbc-canada-business']),
    ("earth.keylevels-usdchf", "US Dollar/Swiss Franc Key Levels", "USDCHF=X", "fx", "Zurich foreign-exchange market", 47.376, 8.541, ['Swiss-franc', 'dollar', 'safe-haven', 'key-levels'], ['earth.snb-interest-rates', 'earth.keylevels-euro-usd']),
    ("earth.keylevels-eurjpy", "Euro/Japanese Yen Key Levels", "EURJPY=X", "fx", "Tokyo foreign-exchange market", 35.682, 139.769, ['euro', 'yen', 'rates', 'key-levels'], ['earth.bank-of-japan-japanese-news', 'earth.keylevels-euro-usd']),
    ("earth.keylevels-usdinr", "US Dollar/Indian Rupee Key Levels", "USDINR=X", "fx", "Mumbai foreign-exchange market", 19.076, 72.877, ['rupee', 'dollar', 'India', 'key-levels'], ['earth.livemint-economy-news', 'earth.economictimes-markets-news']),
    ("earth.keylevels-usdbrl", "US Dollar/Brazilian Real Key Levels", "USDBRL=X", "fx", "São Paulo foreign-exchange market", -23.550, -46.633, ['Brazilian-real', 'dollar', 'commodities', 'key-levels'], ['earth.infomoney-brazil-markets', 'earth.keylevels-brazil-ewz']),
    ("earth.keylevels-usdmxn", "US Dollar/Mexican Peso Key Levels", "USDMXN=X", "fx", "Mexico City foreign-exchange market", 19.432, -99.133, ['Mexican-peso', 'dollar', 'nearshoring', 'key-levels'], ['earth.elfinanciero-mexico-markets', 'earth.keylevels-emerging-eem']),
    ("earth.keylevels-usdzar", "US Dollar/South African Rand Key Levels", "USDZAR=X", "fx", "Johannesburg foreign-exchange market", -26.204, 28.047, ['rand', 'dollar', 'metals', 'emerging-markets', 'key-levels'], ['earth.moneyweb-southafrica-markets', 'earth.keylevels-emerging-eem']),
    ("earth.keylevels-usdkrw", "US Dollar/Korean Won Key Levels", "USDKRW=X", "fx", "Seoul foreign-exchange market", 37.566, 126.978, ['won', 'dollar', 'Korea', 'semiconductors', 'key-levels'], ['earth.hankyung-finance-news', 'earth.keylevels-nasdaq100']),
    ("earth.keylevels-usdcny", "US Dollar/Chinese Yuan Key Levels", "USDCNY=X", "fx", "Shanghai foreign-exchange market", 31.230, 121.474, ['yuan', 'dollar', 'China', 'trade', 'key-levels'], ['earth.scmp-china-economy-news', 'earth.keylevels-china-fxi']),
    ("earth.keylevels-heatingoil", "Heating Oil Key Levels", "HO=F", "energy-commodity", "New York Mercantile Exchange", 40.706, -74.011, ['heating-oil', 'refined-products', 'energy', 'key-levels'], ['earth.keylevels-wti-crude', 'earth.oilprice-energy-news']),
    ("earth.keylevels-gasoline", "RBOB Gasoline Key Levels", "RB=F", "energy-commodity", "New York Mercantile Exchange", 40.706, -74.011, ['gasoline', 'refined-products', 'energy', 'key-levels'], ['earth.keylevels-wti-crude', 'earth.oilprice-energy-news']),
    ("earth.keylevels-soybeanoil", "Soybean Oil Key Levels", "ZL=F", "agricultural-commodity", "Chicago Board of Trade", 41.878, -87.632, ['soybean-oil', 'oilseeds', 'biofuels', 'key-levels'], ['earth.keylevels-soybeans', 'earth.usda-nass-news']),
    ("earth.keylevels-soybeanmeal", "Soybean Meal Key Levels", "ZM=F", "agricultural-commodity", "Chicago Board of Trade", 41.878, -87.632, ['soybean-meal', 'oilseeds', 'feed-grains', 'key-levels'], ['earth.keylevels-soybeans', 'earth.feedstuffs-livestock-news']),
    ("earth.keylevels-coffee", "Coffee Key Levels", "KC=F", "agricultural-commodity", "New York soft commodity market", 40.706, -74.011, ['coffee', 'soft-commodities', 'Brazil', 'key-levels'], ['earth.worldbank-exports-gdp', 'earth.producer-agriculture-news']),
    ("earth.keylevels-cotton", "Cotton Key Levels", "CT=F", "agricultural-commodity", "New York soft commodity market", 40.706, -74.011, ['cotton', 'soft-commodities', 'textiles', 'key-levels'], ['earth.usda-nass-news', 'earth.worldbank-exports-gdp']),
    ("earth.keylevels-sugar", "Sugar Key Levels", "SB=F", "agricultural-commodity", "New York soft commodity market", 40.706, -74.011, ['sugar', 'soft-commodities', 'Brazil', 'biofuels', 'key-levels'], ['earth.worldbank-exports-gdp', 'earth.producer-agriculture-news']),
    ("earth.keylevels-cocoa", "Cocoa Key Levels", "CC=F", "agricultural-commodity", "New York soft commodity market", 40.706, -74.011, ['cocoa', 'soft-commodities', 'West-Africa', 'key-levels'], ['earth.myjoyonline-ghana-business', 'earth.worldbank-exports-gdp']),
    ("earth.keylevels-livecattle", "Live Cattle Key Levels", "LE=F", "agricultural-commodity", "Chicago Mercantile Exchange", 41.878, -87.632, ['live-cattle', 'livestock', 'protein', 'key-levels'], ['earth.beefcentral-livestock-news', 'earth.feedstuffs-livestock-news']),
    ("earth.keylevels-leanhogs", "Lean Hogs Key Levels", "HE=F", "agricultural-commodity", "Chicago Mercantile Exchange", 41.878, -87.632, ['lean-hogs', 'livestock', 'protein', 'key-levels'], ['earth.feedstuffs-livestock-news', 'earth.keylevels-livecattle']),
    ("earth.keylevels-feedercattle", "Feeder Cattle Key Levels", "GF=F", "agricultural-commodity", "Chicago Mercantile Exchange", 41.878, -87.632, ['feeder-cattle', 'livestock', 'protein', 'key-levels'], ['earth.beefcentral-livestock-news', 'earth.keylevels-livecattle']),
    ("earth.keylevels-lumber", "Lumber Key Levels", "LBR=F", "materials-commodity", "Chicago Mercantile Exchange", 41.878, -87.632, ['lumber', 'housing', 'construction', 'key-levels'], ['earth.constructconnect-canada-construction', 'earth.keylevels-realestate-xlre']),

    ("earth.keylevels-etf-spy", "SPY S&P 500 ETF Key Levels", "SPY", "equity-index", "New York financial center", 40.706, -74.011, ['SPY', 'stocks', 'risk-sentiment', 'key-levels'], ["earth.options-sp500-spy", "earth.keylevels-sp500"]),
    ("earth.keylevels-etf-qqq", "QQQ Nasdaq 100 ETF Key Levels", "QQQ", "equity-index", "New York financial center", 40.706, -74.011, ['QQQ', 'technology', 'stocks', 'key-levels'], ["earth.options-nasdaq-qqq", "earth.keylevels-nasdaq100"]),
    ("earth.keylevels-etf-iwm", "IWM Russell 2000 ETF Key Levels", "IWM", "equity-index", "New York financial center", 40.706, -74.011, ['IWM', 'small-caps', 'stocks', 'key-levels'], ["earth.options-russell-iwm", "earth.keylevels-russell2000"]),
    ("earth.keylevels-etf-dia", "DIA Dow Jones ETF Key Levels", "DIA", "equity-index", "New York financial center", 40.706, -74.011, ['DIA', 'Dow', 'blue-chips', 'key-levels'], ["earth.options-dow-dia", "earth.keylevels-dowjones"]),
    ("earth.keylevels-etf-gld", "GLD Gold ETF Key Levels", "GLD", "metals-commodity", "New York financial center", 40.706, -74.011, ['GLD', 'gold', 'metals', 'key-levels'], ["earth.options-gold-gld", "earth.keylevels-gold"]),
    ("earth.keylevels-etf-slv", "SLV Silver ETF Key Levels", "SLV", "metals-commodity", "New York financial center", 40.706, -74.011, ['SLV', 'silver', 'metals', 'key-levels'], ["earth.options-silver-slv", "earth.keylevels-silver"]),
    ("earth.keylevels-etf-uso", "USO Crude Oil ETF Key Levels", "USO", "energy-commodity", "New York financial center", 40.706, -74.011, ['USO', 'crude-oil', 'energy', 'key-levels'], ["earth.options-crude-uso", "earth.keylevels-wti-crude"]),
    ("earth.keylevels-etf-ung", "UNG Natural Gas ETF Key Levels", "UNG", "energy-commodity", "New York financial center", 40.706, -74.011, ['UNG', 'natural-gas', 'energy', 'key-levels'], ["earth.options-natural-gas-ung", "earth.keylevels-natural-gas"]),
    ("earth.keylevels-etf-xbi", "XBI Biotech ETF Key Levels", "XBI", "healthcare-equity", "New York financial center", 40.706, -74.011, ['XBI', 'biotech', 'healthcare', 'key-levels'], ["earth.options-biotech-xbi", "earth.keylevels-biotech-xbi"]),
    ("earth.keylevels-etf-soxx", "SOXX Semiconductor ETF Key Levels", "SOXX", "technology-equity", "New York financial center", 40.706, -74.011, ['SOXX', 'semiconductors', 'technology', 'key-levels'], ["earth.options-semiconductor-soxx", "earth.keylevels-semiconductor-index"]),
    ("earth.keylevels-etf-ewz", "EWZ Brazil ETF Key Levels", "EWZ", "equity-index", "New York financial center", 40.706, -74.011, ['EWZ', 'Brazil', 'emerging-markets', 'key-levels'], ["earth.options-brazil-ewz", "earth.keylevels-brazil-ewz"]),
    ("earth.keylevels-etf-ewj", "EWJ Japan ETF Key Levels", "EWJ", "equity-index", "New York financial center", 40.706, -74.011, ['EWJ', 'Japan', 'yen', 'key-levels'], ["earth.options-japan-ewj", "earth.keylevels-japan-ewj"]),
    ("earth.keylevels-etf-fxi", "FXI China Large-Cap ETF Key Levels", "FXI", "equity-index", "New York financial center", 40.706, -74.011, ['FXI', 'China', 'stocks', 'key-levels'], ["earth.options-china-fxi", "earth.keylevels-china-fxi"]),
    ("earth.keylevels-etf-eem", "EEM Emerging Markets ETF Key Levels", "EEM", "equity-index", "New York financial center", 40.706, -74.011, ['EEM', 'emerging-markets', 'stocks', 'key-levels'], ["earth.options-emerging-eem", "earth.keylevels-emerging-eem"]),
    ("earth.keylevels-etf-efa", "EFA Developed Markets ETF Key Levels", "EFA", "equity-index", "New York financial center", 40.706, -74.011, ['EFA', 'developed-markets', 'stocks', 'key-levels'], ["earth.options-developed-efa", "earth.keylevels-developed-efa"]),
    ("earth.keylevels-etf-lqd", "LQD Investment-Grade Corporate Bond ETF Key Levels", "LQD", "credit", "New York financial center", 40.706, -74.011, ['LQD', 'investment-grade', 'credit', 'key-levels'], ["earth.options-corporate-lqd", "earth.keylevels-corporate-lqd"]),
    ("earth.keylevels-etf-hyg", "HYG High-Yield Bond ETF Key Levels", "HYG", "credit", "New York financial center", 40.706, -74.011, ['HYG', 'high-yield', 'credit', 'key-levels'], ["earth.options-highyield-hyg", "earth.keylevels-highyield-hyg"]),

    ("earth.keylevels-visa", "V Visa Key Levels", "V", "single-stock", "Foster City payments center", 37.558, -122.271, ['V','Visa','payments','financials','key-levels'], ["earth.options-visa", "earth.options-financial-xlf"]),
    ("earth.keylevels-mastercard", "MA Mastercard Key Levels", "MA", "single-stock", "Purchase payments center", 41.040, -73.715, ['MA','Mastercard','payments','financials','key-levels'], ["earth.options-mastercard", "earth.options-financial-xlf"]),
    ("earth.keylevels-costco", "COST Costco Key Levels", "COST", "single-stock", "Issaquah retail center", 47.530, -122.033, ['COST','Costco','retail','consumer-staples','key-levels'], ["earth.options-costco", "earth.options-staples-xlp"]),
    ("earth.keylevels-unitedhealth", "UNH UnitedHealth Key Levels", "UNH", "single-stock", "Minnetonka healthcare center", 44.913, -93.503, ['UNH','UnitedHealth','healthcare','insurance','key-levels'], ["earth.options-unitedhealth", "earth.options-healthcare-xlv"]),
    ("earth.keylevels-johnson-johnson", "JNJ Johnson & Johnson Key Levels", "JNJ", "single-stock", "New Brunswick healthcare center", 40.487, -74.444, ['JNJ','Johnson & Johnson','healthcare','pharmaceuticals','key-levels'], ["earth.options-johnson-johnson", "earth.options-healthcare-xlv"]),
    ("earth.keylevels-home-depot", "HD Home Depot Key Levels", "HD", "single-stock", "Atlanta retail center", 33.750, -84.388, ['HD','Home Depot','retail','housing','key-levels'], ["earth.options-home-depot", "earth.options-discretionary-xly"]),
    ("earth.keylevels-procter-gamble", "PG Procter & Gamble Key Levels", "PG", "single-stock", "Cincinnati consumer center", 39.103, -84.512, ['PG','Procter & Gamble','consumer-staples','household-products','key-levels'], ["earth.options-procter-gamble", "earth.options-staples-xlp"]),
    ("earth.keylevels-abbvie", "ABBV AbbVie Key Levels", "ABBV", "single-stock", "North Chicago pharmaceutical center", 42.325, -87.841, ['ABBV','AbbVie','pharmaceuticals','healthcare','key-levels'], ["earth.options-abbvie", "earth.options-healthcare-xlv"]),
    ("earth.keylevels-bank-of-america", "BAC Bank of America Key Levels", "BAC", "single-stock", "Charlotte banking center", 35.227, -80.843, ['BAC','Bank of America','banks','credit','key-levels'], ["earth.options-bank-of-america", "earth.options-financial-xlf"]),
    ("earth.keylevels-coca-cola", "KO Coca-Cola Key Levels", "KO", "single-stock", "Atlanta consumer center", 33.750, -84.388, ['KO','Coca-Cola','consumer-staples','beverages','key-levels'], ["earth.options-coca-cola", "earth.options-staples-xlp"]),
    ("earth.keylevels-pepsico", "PEP PepsiCo Key Levels", "PEP", "single-stock", "Purchase consumer center", 41.040, -73.715, ['PEP','PepsiCo','consumer-staples','beverages','key-levels'], ["earth.options-pepsico", "earth.options-staples-xlp"]),
    ("earth.keylevels-merck", "MRK Merck Key Levels", "MRK", "single-stock", "Kenilworth pharmaceutical center", 40.676, -74.290, ['MRK','Merck','pharmaceuticals','healthcare','key-levels'], ["earth.options-merck", "earth.options-healthcare-xlv"]),
    ("earth.keylevels-adobe", "ADBE Adobe Key Levels", "ADBE", "single-stock", "San Jose technology center", 37.338, -121.895, ['ADBE','Adobe','software','AI','key-levels'], ["earth.options-adobe", "earth.options-technology-xlk"]),
    ("earth.keylevels-salesforce", "CRM Salesforce Key Levels", "CRM", "single-stock", "San Francisco technology center", 37.774, -122.419, ['CRM','Salesforce','software','cloud','key-levels'], ["earth.options-salesforce", "earth.options-technology-xlk"]),
    ("earth.keylevels-cisco", "CSCO Cisco Key Levels", "CSCO", "single-stock", "San Jose technology center", 37.338, -121.895, ['CSCO','Cisco','networking','technology','key-levels'], ["earth.options-cisco", "earth.options-technology-xlk"]),
    ("earth.keylevels-mcdonalds", "MCD McDonalds Key Levels", "MCD", "single-stock", "Chicago restaurant center", 41.878, -87.632, ['MCD','McDonalds','restaurants','consumer','key-levels'], ["earth.options-mcdonalds", "earth.options-discretionary-xly"]),
    ("earth.keylevels-wells-fargo", "WFC Wells Fargo Key Levels", "WFC", "single-stock", "San Francisco banking center", 37.774, -122.419, ['WFC','Wells Fargo','banks','credit','key-levels'], ["earth.options-wells-fargo", "earth.options-financial-xlf"]),
    ("earth.keylevels-thermo-fisher", "TMO Thermo Fisher Key Levels", "TMO", "single-stock", "Waltham life-sciences center", 42.376, -71.248, ['TMO','Thermo Fisher','life-sciences','healthcare','key-levels'], ["earth.options-thermo-fisher", "earth.options-healthcare-xlv"]),
    ("earth.keylevels-accenture", "ACN Accenture Key Levels", "ACN", "single-stock", "Dublin professional-services center", 53.349, -6.260, ['ACN','Accenture','consulting','enterprise-services','key-levels'], ["earth.options-accenture", "earth.options-technology-xlk"]),
    ("earth.keylevels-danaher", "DHR Danaher Key Levels", "DHR", "single-stock", "Washington life-sciences center", 38.907, -77.036, ['DHR','Danaher','life-sciences','healthcare','key-levels'], ["earth.options-danaher", "earth.options-healthcare-xlv"]),
    ("earth.keylevels-linde", "LIN Linde Key Levels", "LIN", "single-stock", "Guildford industrial-gases center", 51.236, -0.570, ['LIN','Linde','industrial-gases','materials','key-levels'], ["earth.options-linde", "earth.options-materials-xlb"]),
    ("earth.keylevels-nextera", "NEE NextEra Energy Key Levels", "NEE", "single-stock", "Juno Beach utility center", 26.889, -80.057, ['NEE','NextEra Energy','utilities','renewable-energy','key-levels'], ["earth.options-nextera", "earth.options-utilities-xlu"]),
    ("earth.keylevels-philip-morris", "PM Philip Morris Key Levels", "PM", "single-stock", "New York consumer center", 40.706, -74.011, ['PM','Philip Morris','consumer-staples','tobacco','key-levels'], ["earth.options-philip-morris", "earth.options-staples-xlp"]),
    ("earth.keylevels-texas-instruments", "TXN Texas Instruments Key Levels", "TXN", "single-stock", "Dallas semiconductor center", 32.776, -96.797, ['TXN','Texas Instruments','semiconductors','analog-chips','key-levels'], ["earth.options-texas-instruments", "earth.options-semiconductor-smh"]),
    ("earth.keylevels-ups", "UPS UPS Key Levels", "UPS", "single-stock", "Atlanta logistics center", 33.750, -84.388, ['UPS','UPS','logistics','shipping','key-levels'], ["earth.options-ups", "earth.options-industrials-xli"]),
    ("earth.keylevels-rtx", "RTX RTX Key Levels", "RTX", "single-stock", "Arlington aerospace-defense center", 38.881, -77.104, ['RTX','RTX','aerospace','defense','key-levels'], ["earth.options-rtx", "earth.options-industrials-xli"]),
    ("earth.keylevels-honeywell", "HON Honeywell Key Levels", "HON", "single-stock", "Charlotte industrial center", 35.227, -80.843, ['HON','Honeywell','industrials','automation','key-levels'], ["earth.options-honeywell", "earth.options-industrials-xli"]),
    ("earth.keylevels-lowes", "LOW Lowes Key Levels", "LOW", "single-stock", "Mooresville retail center", 35.584, -80.810, ['LOW','Lowes','retail','housing','key-levels'], ["earth.options-lowes", "earth.options-discretionary-xly"]),
    ("earth.keylevels-ibm", "IBM IBM Key Levels", "IBM", "single-stock", "Armonk technology center", 41.126, -73.714, ['IBM','IBM','enterprise-software','AI','key-levels'], ["earth.options-ibm", "earth.options-technology-xlk"]),
    ("earth.keylevels-qualcomm", "QCOM Qualcomm Key Levels", "QCOM", "single-stock", "San Diego semiconductor center", 32.715, -117.161, ['QCOM','Qualcomm','semiconductors','wireless','key-levels'], ["earth.options-qualcomm", "earth.options-semiconductor-smh"]),
    ("earth.keylevels-amgen", "AMGN Amgen Key Levels", "AMGN", "single-stock", "Thousand Oaks biotech center", 34.170, -118.837, ['AMGN','Amgen','biotech','pharmaceuticals','key-levels'], ["earth.options-amgen", "earth.options-biotech-xbi"]),
    ("earth.keylevels-caterpillar", "CAT Caterpillar Key Levels", "CAT", "single-stock", "Irving industrial center", 32.814, -96.949, ['CAT','Caterpillar','machinery','construction','key-levels'], ["earth.options-caterpillar", "earth.options-industrials-xli"]),
    ("earth.keylevels-ge-aerospace", "GE GE Aerospace Key Levels", "GE", "single-stock", "Cincinnati aerospace center", 39.103, -84.512, ['GE','GE Aerospace','aerospace','industrials','key-levels'], ["earth.options-ge-aerospace", "earth.options-industrials-xli"]),
    ("earth.keylevels-starbucks", "SBUX Starbucks Key Levels", "SBUX", "single-stock", "Seattle restaurant center", 47.606, -122.332, ['SBUX','Starbucks','restaurants','consumer','key-levels'], ["earth.options-starbucks", "earth.options-discretionary-xly"]),
    ("earth.keylevels-deere", "DE Deere Key Levels", "DE", "single-stock", "Moline machinery center", 41.506, -90.515, ['DE','Deere','agriculture','machinery','key-levels'], ["earth.options-deere", "earth.options-industrials-xli"]),
    ("earth.keylevels-lockheed-martin", "LMT Lockheed Martin Key Levels", "LMT", "single-stock", "Bethesda defense center", 38.984, -77.094, ['LMT','Lockheed Martin','defense','aerospace','key-levels'], ["earth.options-lockheed-martin", "earth.options-industrials-xli"]),
    ("earth.keylevels-booking", "BKNG Booking Holdings Key Levels", "BKNG", "single-stock", "Norwalk travel center", 41.117, -73.408, ['BKNG','Booking Holdings','travel','consumer','key-levels'], ["earth.options-booking", "earth.options-discretionary-xly"]),
    ("earth.keylevels-intuitive-surgical", "ISRG Intuitive Surgical Key Levels", "ISRG", "single-stock", "Sunnyvale medical-device center", 37.368, -122.036, ['ISRG','Intuitive Surgical','medical-devices','healthcare','key-levels'], ["earth.options-intuitive-surgical", "earth.options-healthcare-xlv"]),
    ("earth.keylevels-servicenow", "NOW ServiceNow Key Levels", "NOW", "single-stock", "Santa Clara software center", 37.354, -121.955, ['NOW','ServiceNow','software','cloud','key-levels'], ["earth.options-servicenow", "earth.options-technology-xlk"]),
    ("earth.keylevels-intuit", "INTU Intuit Key Levels", "INTU", "single-stock", "Mountain View software center", 37.422, -122.084, ['INTU','Intuit','software','fintech','key-levels'], ["earth.options-intuit", "earth.options-technology-xlk"]),
    ("earth.keylevels-total-market-vti", "VTI Vanguard Total Stock Market ETF Key Levels", "VTI", "broad-equity-etf", "New York financial center", 40.706, -74.011, ['VTI','Vanguard Total Stock Market ETF','total-market','US-equities','key-levels'], ["earth.options-total-market-vti", "earth.keylevels-sp500"]),
    ("earth.keylevels-sp500-voo", "VOO Vanguard S&P 500 ETF Key Levels", "VOO", "broad-equity-etf", "New York financial center", 40.706, -74.011, ['VOO','Vanguard S&P 500 ETF','S&P-500','US-equities','key-levels'], ["earth.options-sp500-voo", "earth.keylevels-sp500"]),
    ("earth.keylevels-sp500-ivv", "IVV iShares Core S&P 500 ETF Key Levels", "IVV", "broad-equity-etf", "New York financial center", 40.706, -74.011, ['IVV','iShares Core S&P 500 ETF','S&P-500','US-equities','key-levels'], ["earth.options-sp500-ivv", "earth.keylevels-sp500"]),
    ("earth.keylevels-midcap-mdy", "MDY SPDR S&P MidCap 400 ETF Key Levels", "MDY", "midcap-equity-etf", "New York financial center", 40.706, -74.011, ['MDY','SPDR S&P MidCap 400 ETF','mid-cap','US-equities','key-levels'], ["earth.options-midcap-mdy", "earth.keylevels-russell2000"]),
    ("earth.keylevels-smallcap-ijr", "IJR iShares Core S&P Small-Cap ETF Key Levels", "IJR", "smallcap-equity-etf", "New York financial center", 40.706, -74.011, ['IJR','iShares Core S&P Small-Cap ETF','small-cap','US-equities','key-levels'], ["earth.options-smallcap-ijr", "earth.keylevels-russell2000"]),
    ("earth.keylevels-midcap-ijh", "IJH iShares Core S&P Mid-Cap ETF Key Levels", "IJH", "midcap-equity-etf", "New York financial center", 40.706, -74.011, ['IJH','iShares Core S&P Mid-Cap ETF','mid-cap','US-equities','key-levels'], ["earth.options-midcap-ijh", "earth.keylevels-russell2000"]),
    ("earth.keylevels-russell1000-iwb", "IWB iShares Russell 1000 ETF Key Levels", "IWB", "broad-equity-etf", "New York financial center", 40.706, -74.011, ['IWB','iShares Russell 1000 ETF','Russell-1000','US-equities','key-levels'], ["earth.options-russell1000-iwb", "earth.keylevels-sp500"]),
    ("earth.keylevels-growth-iwf", "IWF iShares Russell 1000 Growth ETF Key Levels", "IWF", "growth-equity-etf", "New York financial center", 40.706, -74.011, ['IWF','iShares Russell 1000 Growth ETF','growth-stocks','US-equities','key-levels'], ["earth.options-growth-iwf", "earth.keylevels-nasdaq100"]),
    ("earth.keylevels-dividend-dvy", "DVY iShares Select Dividend ETF Key Levels", "DVY", "dividend-equity-etf", "New York financial center", 40.706, -74.011, ['DVY','iShares Select Dividend ETF','dividends','value-stocks','key-levels'], ["earth.options-dividend-dvy", "earth.keylevels-sp500"]),
    ("earth.keylevels-dividend-schd", "SCHD Schwab US Dividend Equity ETF Key Levels", "SCHD", "dividend-equity-etf", "New York financial center", 40.706, -74.011, ['SCHD','Schwab US Dividend Equity ETF','dividends','quality-stocks','key-levels'], ["earth.options-dividend-schd", "earth.keylevels-sp500"]),
    ("earth.keylevels-dividend-vig", "VIG Vanguard Dividend Appreciation ETF Key Levels", "VIG", "dividend-equity-etf", "New York financial center", 40.706, -74.011, ['VIG','Vanguard Dividend Appreciation ETF','dividend-growth','quality-stocks','key-levels'], ["earth.options-dividend-vig", "earth.keylevels-sp500"]),
    ("earth.keylevels-short-treasury-shy", "SHY iShares 1-3 Year Treasury ETF Key Levels", "SHY", "treasury-etf", "New York financial center", 40.706, -74.011, ['SHY','iShares 1-3 Year Treasury ETF','Treasuries','front-end-rates','key-levels'], ["earth.options-short-treasury-shy", "earth.keylevels-us-10y"]),
    ("earth.keylevels-tips-tip", "TIP iShares TIPS Bond ETF Key Levels", "TIP", "inflation-bond-etf", "New York financial center", 40.706, -74.011, ['TIP','iShares TIPS Bond ETF','TIPS','inflation','real-rates','key-levels'], ["earth.options-tips-tip", "earth.keylevels-us-10y"]),
    ("earth.keylevels-aggregate-agg", "AGG iShares Core US Aggregate Bond ETF Key Levels", "AGG", "bond-etf", "New York financial center", 40.706, -74.011, ['AGG','iShares Core US Aggregate Bond ETF','bonds','interest-rates','key-levels'], ["earth.options-aggregate-agg", "earth.keylevels-us-10y"]),
    ("earth.keylevels-total-bond-bnd", "BND Vanguard Total Bond Market ETF Key Levels", "BND", "bond-etf", "New York financial center", 40.706, -74.011, ['BND','Vanguard Total Bond Market ETF','bonds','interest-rates','key-levels'], ["earth.options-total-bond-bnd", "earth.keylevels-us-10y"]),
    ("earth.keylevels-municipal-mub", "MUB iShares National Muni Bond ETF Key Levels", "MUB", "municipal-bond-etf", "New York financial center", 40.706, -74.011, ['MUB','iShares National Muni Bond ETF','municipal-bonds','interest-rates','key-levels'], ["earth.options-municipal-mub", "earth.keylevels-us-10y"]),
    ("earth.keylevels-pound-fxb", "FXB Invesco CurrencyShares British Pound ETF Key Levels", "FXB", "currency-etf", "New York financial center", 40.706, -74.011, ['FXB','Invesco CurrencyShares British Pound ETF','British-pound','FX','dollar','key-levels'], ["earth.options-pound-fxb", "earth.keylevels-euro-usd"]),
    ("earth.keylevels-franc-fxf", "FXF Invesco CurrencyShares Swiss Franc ETF Key Levels", "FXF", "currency-etf", "New York financial center", 40.706, -74.011, ['FXF','Invesco CurrencyShares Swiss Franc ETF','Swiss-franc','FX','safe-haven','key-levels'], ["earth.options-franc-fxf", "earth.keylevels-euro-usd"]),
    ("earth.keylevels-metals-mining-xme", "XME SPDR Metals and Mining ETF Key Levels", "XME", "metals-mining-etf", "New York financial center", 40.706, -74.011, ['XME','SPDR Metals and Mining ETF','metals','mining','commodities','key-levels'], ["earth.options-metals-mining-xme", "earth.keylevels-copperminers-copx"]),
    ("earth.keylevels-rare-earth-remx", "REMX VanEck Rare Earth Strategic Metals ETF Key Levels", "REMX", "strategic-metals-etf", "New York financial center", 40.706, -74.011, ['REMX','VanEck Rare Earth Strategic Metals ETF','rare-earths','critical-minerals','China','key-levels'], ["earth.options-rare-earth-remx", "earth.keylevels-uranium-ura"]),
    ("earth.keylevels-solar-tan", "TAN Invesco Solar ETF Key Levels", "TAN", "solar-etf", "New York financial center", 40.706, -74.011, ['TAN','Invesco Solar ETF','solar','renewable-energy','clean-energy','key-levels'], ["earth.options-solar-tan", "earth.keylevels-utilities-xlu"]),
    ("earth.keylevels-homebuilders-xhb", "XHB SPDR S&P Homebuilders ETF Key Levels", "XHB", "homebuilder-etf", "New York financial center", 40.706, -74.011, ['XHB','SPDR S&P Homebuilders ETF','homebuilders','housing','mortgage-rates','key-levels'], ["earth.options-homebuilders-xhb", "earth.keylevels-realestate-xlre"]),
    ("earth.keylevels-home-construction-itb", "ITB iShares US Home Construction ETF Key Levels", "ITB", "homebuilder-etf", "New York financial center", 40.706, -74.011, ['ITB','iShares US Home Construction ETF','homebuilders','housing','construction','key-levels'], ["earth.options-home-construction-itb", "earth.keylevels-realestate-xlre"]),
    ("earth.keylevels-nasdaq-bull-tqqq", "TQQQ ProShares UltraPro QQQ ETF Key Levels", "TQQQ", "leveraged-equity-etf", "New York financial center", 40.706, -74.011, ['TQQQ','ProShares UltraPro QQQ ETF','leveraged-ETF','Nasdaq','momentum','key-levels'], ["earth.options-nasdaq-bull-tqqq", "earth.keylevels-nasdaq100"]),
    ("earth.keylevels-nasdaq-bear-sqqq", "SQQQ ProShares UltraPro Short QQQ ETF Key Levels", "SQQQ", "inverse-equity-etf", "New York financial center", 40.706, -74.011, ['SQQQ','ProShares UltraPro Short QQQ ETF','inverse-ETF','Nasdaq','hedging','key-levels'], ["earth.options-nasdaq-bear-sqqq", "earth.keylevels-nasdaq100"]),
    ("earth.keylevels-semiconductor-bull-soxl", "SOXL Direxion Daily Semiconductor Bull 3X ETF Key Levels", "SOXL", "leveraged-semiconductor-etf", "New York financial center", 40.706, -74.011, ['SOXL','Direxion Daily Semiconductor Bull 3X ETF','leveraged-ETF','semiconductors','momentum','key-levels'], ["earth.options-semiconductor-bull-soxl", "earth.keylevels-semiconductor-smh"]),
    ("earth.keylevels-semiconductor-bear-soxs", "SOXS Direxion Daily Semiconductor Bear 3X ETF Key Levels", "SOXS", "inverse-semiconductor-etf", "New York financial center", 40.706, -74.011, ['SOXS','Direxion Daily Semiconductor Bear 3X ETF','inverse-ETF','semiconductors','hedging','key-levels'], ["earth.options-semiconductor-bear-soxs", "earth.keylevels-semiconductor-smh"]),
    ("earth.keylevels-sp500-bull-spxl", "SPXL Direxion Daily S&P 500 Bull 3X ETF Key Levels", "SPXL", "leveraged-equity-etf", "New York financial center", 40.706, -74.011, ['SPXL','Direxion Daily S&P 500 Bull 3X ETF','leveraged-ETF','S&P-500','momentum','key-levels'], ["earth.options-sp500-bull-spxl", "earth.keylevels-sp500"]),
    ("earth.keylevels-sp500-bear-spxs", "SPXS Direxion Daily S&P 500 Bear 3X ETF Key Levels", "SPXS", "inverse-equity-etf", "New York financial center", 40.706, -74.011, ['SPXS','Direxion Daily S&P 500 Bear 3X ETF','inverse-ETF','S&P-500','hedging','key-levels'], ["earth.options-sp500-bear-spxs", "earth.keylevels-sp500"]),
    ("earth.keylevels-smallcap-bull-tna", "TNA Direxion Daily Small Cap Bull 3X ETF Key Levels", "TNA", "leveraged-smallcap-etf", "New York financial center", 40.706, -74.011, ['TNA','Direxion Daily Small Cap Bull 3X ETF','leveraged-ETF','small-cap','momentum','key-levels'], ["earth.options-smallcap-bull-tna", "earth.keylevels-russell2000"]),
    ("earth.keylevels-volatility-uvxy", "UVXY ProShares Ultra VIX Short-Term Futures ETF Key Levels", "UVXY", "volatility-etf", "New York financial center", 40.706, -74.011, ['UVXY','ProShares Ultra VIX Short-Term Futures ETF','volatility','VIX-futures','hedging','key-levels'], ["earth.options-volatility-uvxy", "earth.keylevels-vix"]),
    ("earth.keylevels-eli-lilly", "LLY Eli Lilly Key Levels", "LLY", "single-stock", "Indianapolis pharmaceutical center", 39.768, -86.158, ['LLY','Eli Lilly','pharmaceuticals','GLP-1','healthcare','key-levels'], ["earth.options-eli-lilly", "earth.options-healthcare-xlv"]),
    ("earth.keylevels-walmart", "WMT Walmart Key Levels", "WMT", "single-stock", "Bentonville retail center", 36.372, -94.208, ['WMT','Walmart','retail','consumer-staples','key-levels'], ["earth.options-walmart", "earth.options-staples-xlp"]),
    ("earth.keylevels-abbott", "ABT Abbott Laboratories Key Levels", "ABT", "single-stock", "Abbott Park healthcare center", 42.302, -87.953, ['ABT','Abbott Laboratories','medical-devices','healthcare','key-levels'], ["earth.options-abbott", "earth.options-healthcare-xlv"]),
    ("earth.keylevels-att", "T AT&T Key Levels", "T", "single-stock", "Dallas telecom center", 32.776, -96.797, ['T','AT&T','telecom','communications','key-levels'], ["earth.options-att", "earth.options-communication-xlc"]),
    ("earth.keylevels-verizon", "VZ Verizon Key Levels", "VZ", "single-stock", "New York telecom center", 40.706, -74.011, ['VZ','Verizon','telecom','communications','key-levels'], ["earth.options-verizon", "earth.options-communication-xlc"]),
    ("earth.keylevels-comcast", "CMCSA Comcast Key Levels", "CMCSA", "single-stock", "Philadelphia media center", 39.952, -75.165, ['CMCSA','Comcast','media','broadband','key-levels'], ["earth.options-comcast", "earth.options-communication-xlc"]),
    ("earth.keylevels-pfizer", "PFE Pfizer Key Levels", "PFE", "single-stock", "New York pharmaceutical center", 40.706, -74.011, ['PFE','Pfizer','pharmaceuticals','healthcare','key-levels'], ["earth.options-pfizer", "earth.options-healthcare-xlv"]),
    ("earth.keylevels-nike", "NKE Nike Key Levels", "NKE", "single-stock", "Beaverton consumer center", 45.487, -122.803, ['NKE','Nike','consumer','apparel','key-levels'], ["earth.options-nike", "earth.options-discretionary-xly"]),
    ("earth.keylevels-disney", "DIS Disney Key Levels", "DIS", "single-stock", "Burbank media center", 34.180, -118.309, ['DIS','Disney','media','entertainment','key-levels'], ["earth.options-disney", "earth.options-communication-xlc"]),
    ("earth.keylevels-uber", "UBER Uber Key Levels", "UBER", "single-stock", "San Francisco mobility center", 37.774, -122.419, ['UBER','Uber','mobility','logistics','key-levels'], ["earth.options-uber", "earth.options-industrials-xli"]),
    ("earth.keylevels-airbnb", "ABNB Airbnb Key Levels", "ABNB", "single-stock", "San Francisco travel center", 37.774, -122.419, ['ABNB','Airbnb','travel','consumer','key-levels'], ["earth.options-airbnb", "earth.options-discretionary-xly"]),
    ("earth.keylevels-tsmc", "TSM TSMC Key Levels", "TSM", "single-stock", "Hsinchu semiconductor center", 24.803, 120.965, ['TSM','TSMC','semiconductors','foundry','Taiwan','key-levels'], ["earth.options-tsmc", "earth.options-semiconductor-smh"]),
    ("earth.keylevels-alibaba", "BABA Alibaba Key Levels", "BABA", "single-stock", "Hangzhou ecommerce center", 30.274, 120.155, ['BABA','Alibaba','ecommerce','China','cloud','key-levels'], ["earth.options-alibaba", "earth.options-china-fxi"]),
    ("earth.keylevels-asml", "ASML ASML Key Levels", "ASML", "single-stock", "Veldhoven semiconductor-equipment center", 51.415, 5.409, ['ASML','ASML','semiconductors','lithography','equipment','key-levels'], ["earth.options-asml", "earth.options-semiconductor-smh"]),
    ("earth.keylevels-novo-nordisk", "NVO Novo Nordisk Key Levels", "NVO", "single-stock", "Bagsvaerd pharmaceutical center", 55.762, 12.455, ['NVO','Novo Nordisk','pharmaceuticals','GLP-1','healthcare','key-levels'], ["earth.options-novo-nordisk", "earth.options-healthcare-xlv"]),
    ("earth.keylevels-toyota", "TM Toyota Key Levels", "TM", "single-stock", "Toyota City automotive center", 35.082, 137.156, ['TM','Toyota','automobiles','manufacturing','key-levels'], ["earth.options-toyota", "earth.options-discretionary-xly"]),
    ("earth.keylevels-sap", "SAP SAP Key Levels", "SAP", "single-stock", "Walldorf software center", 49.306, 8.642, ['SAP','SAP','software','enterprise-software','key-levels'], ["earth.options-sap", "earth.options-technology-xlk"]),
    ("earth.keylevels-arm-holdings", "ARM Arm Holdings Key Levels", "ARM", "single-stock", "Cambridge semiconductor center", 52.205, 0.119, ['ARM','Arm Holdings','semiconductors','CPU','AI','key-levels'], ["earth.options-arm-holdings", "earth.options-semiconductor-smh"]),
    ("earth.keylevels-crowdstrike", "CRWD CrowdStrike Key Levels", "CRWD", "single-stock", "Austin cybersecurity center", 30.267, -97.743, ['CRWD','CrowdStrike','cybersecurity','software','key-levels'], ["earth.options-crowdstrike", "earth.options-technology-xlk"]),
    ("earth.keylevels-palo-alto-networks", "PANW Palo Alto Networks Key Levels", "PANW", "single-stock", "Santa Clara cybersecurity center", 37.354, -121.955, ['PANW','Palo Alto Networks','cybersecurity','software','key-levels'], ["earth.options-palo-alto-networks", "earth.options-technology-xlk"]),
    ("earth.keylevels-cloudflare", "NET Cloudflare Key Levels", "NET", "single-stock", "San Francisco cloud-security center", 37.774, -122.419, ['NET','Cloudflare','cloud','cybersecurity','key-levels'], ["earth.options-cloudflare", "earth.options-technology-xlk"]),
    ("earth.keylevels-snowflake", "SNOW Snowflake Key Levels", "SNOW", "single-stock", "Bozeman data-cloud center", 45.677, -111.042, ['SNOW','Snowflake','cloud','data-software','key-levels'], ["earth.options-snowflake", "earth.options-technology-xlk"]),
    ("earth.keylevels-datadog", "DDOG Datadog Key Levels", "DDOG", "single-stock", "New York observability center", 40.706, -74.011, ['DDOG','Datadog','cloud','observability','key-levels'], ["earth.options-datadog", "earth.options-technology-xlk"]),
    ("earth.keylevels-zscaler", "ZS Zscaler Key Levels", "ZS", "single-stock", "San Jose cybersecurity center", 37.338, -121.895, ['ZS','Zscaler','cybersecurity','cloud','key-levels'], ["earth.options-zscaler", "earth.options-technology-xlk"]),
    ("earth.keylevels-mongodb", "MDB MongoDB Key Levels", "MDB", "single-stock", "New York software center", 40.706, -74.011, ['MDB','MongoDB','software','databases','key-levels'], ["earth.options-mongodb", "earth.options-technology-xlk"]),
    ("earth.keylevels-shopify", "SHOP Shopify Key Levels", "SHOP", "single-stock", "Ottawa ecommerce center", 45.421, -75.697, ['SHOP','Shopify','ecommerce','software','key-levels'], ["earth.options-shopify", "earth.options-technology-xlk"]),
    ("earth.keylevels-ford", "F Ford Key Levels", "F", "single-stock", "Dearborn automotive center", 42.322, -83.176, ['F','Ford','automobiles','manufacturing','key-levels'], ["earth.options-ford", "earth.options-discretionary-xly"]),
    ("earth.keylevels-general-motors", "GM General Motors Key Levels", "GM", "single-stock", "Detroit automotive center", 42.331, -83.045, ['GM','General Motors','automobiles','manufacturing','key-levels'], ["earth.options-general-motors", "earth.options-discretionary-xly"]),
    ("earth.keylevels-paypal", "PYPL PayPal Key Levels", "PYPL", "single-stock", "San Jose payments center", 37.338, -121.895, ['PYPL','PayPal','payments','fintech','key-levels'], ["earth.options-paypal", "earth.options-financial-xlf"]),
    ("earth.keylevels-blackstone", "BX Blackstone Key Levels", "BX", "single-stock", "New York asset-management center", 40.706, -74.011, ['BX','Blackstone','asset-management','private-equity','key-levels'], ["earth.options-blackstone", "earth.options-financial-xlf"]),
    ("earth.keylevels-blackrock", "BLK BlackRock Key Levels", "BLK", "single-stock", "New York asset-management center", 40.706, -74.011, ['BLK','BlackRock','asset-management','ETFs','key-levels'], ["earth.options-blackrock", "earth.options-financial-xlf"]),
    ("earth.keylevels-goldman-sachs", "GS Goldman Sachs Key Levels", "GS", "single-stock", "New York banking center", 40.706, -74.011, ['GS','Goldman Sachs','banks','capital-markets','key-levels'], ["earth.options-goldman-sachs", "earth.options-financial-xlf"]),
    ("earth.keylevels-morgan-stanley", "MS Morgan Stanley Key Levels", "MS", "single-stock", "New York banking center", 40.706, -74.011, ['MS','Morgan Stanley','banks','capital-markets','key-levels'], ["earth.options-morgan-stanley", "earth.options-financial-xlf"]),
    ("earth.keylevels-citigroup", "C Citigroup Key Levels", "C", "single-stock", "New York banking center", 40.706, -74.011, ['C','Citigroup','banks','credit','key-levels'], ["earth.options-citigroup", "earth.options-financial-xlf"]),
    ("earth.keylevels-charles-schwab", "SCHW Charles Schwab Key Levels", "SCHW", "single-stock", "Westlake brokerage center", 32.991, -97.193, ['SCHW','Charles Schwab','brokerage','asset-management','key-levels'], ["earth.options-charles-schwab", "earth.options-financial-xlf"]),
    ("earth.keylevels-progressive", "PGR Progressive Key Levels", "PGR", "single-stock", "Mayfield Village insurance center", 41.548, -81.443, ['PGR','Progressive','insurance','financials','key-levels'], ["earth.options-progressive", "earth.options-financial-xlf"]),
    ("earth.keylevels-chubb", "CB Chubb Key Levels", "CB", "single-stock", "Zurich insurance center", 47.376, 8.541, ['CB','Chubb','insurance','financials','key-levels'], ["earth.options-chubb", "earth.options-financial-xlf"]),
    ("earth.keylevels-travelers", "TRV Travelers Key Levels", "TRV", "single-stock", "New York insurance center", 40.706, -74.011, ['TRV','Travelers','insurance','financials','key-levels'], ["earth.options-travelers", "earth.options-financial-xlf"]),
    ("earth.keylevels-american-express", "AXP American Express Key Levels", "AXP", "single-stock", "New York payments center", 40.706, -74.011, ['AXP','American Express','payments','consumer-credit','key-levels'], ["earth.options-american-express", "earth.options-financial-xlf"]),
    ("earth.keylevels-sp-global", "SPGI S&P Global Key Levels", "SPGI", "single-stock", "New York financial-data center", 40.706, -74.011, ['SPGI','S&P Global','financial-data','credit-ratings','key-levels'], ["earth.options-sp-global", "earth.options-financial-xlf"]),
    ("earth.keylevels-vix9d", "9-Day VIX Key Levels", "^VIX9D", "volatility-index", "Chicago Board Options Exchange", 41.876, -87.632, ['VIX9D','9-Day VIX','VIX9D','volatility','short-dated-options','term-structure','key-levels'], ["earth.keylevels-vix", "earth.options-vix"]),
    ("earth.keylevels-vix3m", "3-Month VIX Key Levels", "^VIX3M", "volatility-index", "Chicago Board Options Exchange", 41.876, -87.632, ['VIX3M','3-Month VIX','VIX3M','volatility','term-structure','options','key-levels'], ["earth.keylevels-vix", "earth.cboe-volatility-term-structure"]),
    ("earth.keylevels-vix6m", "6-Month VIX Key Levels", "^VIX6M", "volatility-index", "Chicago Board Options Exchange", 41.876, -87.632, ['VIX6M','6-Month VIX','VIX6M','volatility','term-structure','options','key-levels'], ["earth.keylevels-vix3m", "earth.cboe-volatility-term-structure"]),
    ("earth.keylevels-vvix", "VVIX Volatility-of-Volatility Key Levels", "^VVIX", "volatility-index", "Chicago Board Options Exchange", 41.876, -87.632, ['VVIX','VVIX Volatility-of-Volatility','VVIX','volatility-of-volatility','options','tail-risk','key-levels'], ["earth.keylevels-vix", "earth.options-vix"]),
    ("earth.keylevels-skew", "CBOE SKEW Tail-Risk Index Key Levels", "^SKEW", "volatility-index", "Chicago Board Options Exchange", 41.876, -87.632, ['SKEW','CBOE SKEW Tail-Risk Index','SKEW','tail-risk','options','crash-protection','key-levels'], ["earth.keylevels-vix", "earth.options-sp500-spy"]),
    ("earth.keylevels-vxn", "Nasdaq 100 Volatility Index Key Levels", "^VXN", "volatility-index", "Chicago Board Options Exchange", 41.876, -87.632, ['VXN','Nasdaq 100 Volatility Index','VXN','Nasdaq','volatility','technology-options','key-levels'], ["earth.keylevels-nasdaq100", "earth.options-nasdaq-qqq"]),
    ("earth.keylevels-vxd", "Dow Jones Volatility Index Key Levels", "^VXD", "volatility-index", "Chicago Board Options Exchange", 41.876, -87.632, ['VXD','Dow Jones Volatility Index','VXD','Dow-Jones','volatility','options','key-levels'], ["earth.keylevels-dowjones", "earth.options-dow-dia"]),
    ("earth.keylevels-move", "MOVE Treasury Volatility Index Key Levels", "^MOVE", "rates-volatility", "New York financial center", 40.706, -74.011, ['MOVE','MOVE Treasury Volatility Index','MOVE','Treasury-volatility','rates','bond-options','key-levels'], ["earth.keylevels-us-10y", "earth.options-treasury-tlt"]),
    ("earth.keylevels-irx", "13-Week Treasury Yield Index Key Levels", "^IRX", "rates", "New York financial center", 40.706, -74.011, ['IRX','13-Week Treasury Yield Index','IRX','Treasury-bills','front-end-rates','Federal-Reserve','key-levels'], ["earth.treasury-yield-curve", "earth.fred-dgs10"]),
    ("earth.keylevels-fvx", "5-Year Treasury Yield Index Key Levels", "^FVX", "rates", "New York financial center", 40.706, -74.011, ['FVX','5-Year Treasury Yield Index','FVX','Treasuries','interest-rates','duration','key-levels'], ["earth.treasury-yield-curve", "earth.keylevels-us-10y"]),
    ("earth.keylevels-tyx", "30-Year Treasury Yield Index Key Levels", "^TYX", "rates", "New York financial center", 40.706, -74.011, ['TYX','30-Year Treasury Yield Index','TYX','Treasuries','long-end-rates','duration','key-levels'], ["earth.treasury-yield-curve", "earth.options-treasury-tlt"]),
    ("earth.keylevels-dollar-index", "US Dollar Index Key Levels", "DX-Y.NYB", "fx", "New York financial center", 40.706, -74.011, ['DX-Y.NYB','US Dollar Index','DXY','dollar','FX','global-liquidity','key-levels'], ["earth.keylevels-euro-usd", "earth.keylevels-dollar-yen"]),
    ("earth.keylevels-xau-gold-silver", "PHLX Gold and Silver Index Key Levels", "^XAU", "metals-equity-index", "Philadelphia exchange center", 39.952, -75.165, ['XAU','PHLX Gold and Silver Index','XAU','gold-miners','silver-miners','metals','key-levels'], ["earth.keylevels-gold", "earth.options-goldminers-gdx"]),
    ("earth.keylevels-hui-gold-bugs", "HUI Gold Bugs Index Key Levels", "^HUI", "metals-equity-index", "New York financial center", 40.706, -74.011, ['HUI','HUI Gold Bugs Index','HUI','gold-miners','metals','inflation-hedge','key-levels'], ["earth.keylevels-gold", "earth.options-goldminers-gdx"]),
    ("earth.keylevels-osx-oil-services", "PHLX Oil Services Index Key Levels", "^OSX", "energy-equity-index", "Philadelphia exchange center", 39.952, -75.165, ['OSX','PHLX Oil Services Index','OSX','oil-services','energy','drilling','key-levels'], ["earth.keylevels-oil-services-oih", "earth.options-oil-services-oih"]),
    ("earth.keylevels-bkx-banks", "KBW Nasdaq Bank Index Key Levels", "^BKX", "financial-equity-index", "New York financial center", 40.706, -74.011, ['BKX','KBW Nasdaq Bank Index','BKX','banks','financials','credit','key-levels'], ["earth.keylevels-financial-xlf", "earth.options-financial-xlf"]),

    ("earth.keylevels-mara", "MARA MARA Holdings Key Levels", "MARA", "single-stock", "Fort Lauderdale bitcoin-mining center", 26.122, -80.137, ["MARA", "MARA Holdings", "Bitcoin", "crypto-mining", "key-levels"], ["earth.options-mara", "earth.options-bitcoin-ibit"]),
    ("earth.keylevels-riot-platforms", "RIOT Riot Platforms Key Levels", "RIOT", "single-stock", "Castle Rock bitcoin-mining center", 39.372, -104.856, ["RIOT", "Riot Platforms", "Bitcoin", "crypto-mining", "key-levels"], ["earth.options-riot-platforms", "earth.options-bitcoin-ibit"]),
    ("earth.keylevels-cleanspark", "CLSK CleanSpark Key Levels", "CLSK", "single-stock", "Henderson bitcoin-mining center", 36.04, -115.037, ["CLSK", "CleanSpark", "Bitcoin", "crypto-mining", "key-levels"], ["earth.options-cleanspark", "earth.options-bitcoin-ibit"]),
    ("earth.keylevels-hut-8", "HUT Hut 8 Key Levels", "HUT", "single-stock", "Miami bitcoin-mining center", 25.761, -80.191, ["HUT", "Hut 8", "Bitcoin", "crypto-mining", "key-levels"], ["earth.options-hut-8", "earth.options-bitcoin-ibit"]),
    ("earth.keylevels-terawulf", "WULF TeraWulf Key Levels", "WULF", "single-stock", "Easton Maryland corporate center", 38.774, -76.076, ["WULF", "TeraWulf", "Bitcoin", "crypto-mining", "key-levels"], ["earth.options-terawulf", "earth.options-bitcoin-ibit"]),
    ("earth.keylevels-core-scientific", "CORZ Core Scientific Key Levels", "CORZ", "single-stock", "Austin bitcoin-mining center", 30.267, -97.743, ["CORZ", "Core Scientific", "Bitcoin", "crypto-mining", "key-levels"], ["earth.options-core-scientific", "earth.options-bitcoin-ibit"]),
    ("earth.keylevels-sofi", "SOFI SoFi Technologies Key Levels", "SOFI", "single-stock", "San Francisco fintech center", 37.774, -122.419, ["SOFI", "SoFi Technologies", "fintech", "consumer-credit", "key-levels"], ["earth.options-sofi", "earth.options-financial-xlf"]),
    ("earth.keylevels-roblox", "RBLX Roblox Key Levels", "RBLX", "single-stock", "San Mateo gaming center", 37.562, -122.325, ["RBLX", "Roblox", "gaming", "consumer", "key-levels"], ["earth.options-roblox", "earth.options-discretionary-xly"]),
    ("earth.keylevels-draftkings", "DKNG DraftKings Key Levels", "DKNG", "single-stock", "Boston sports-betting center", 42.36, -71.058, ["DKNG", "DraftKings", "sports-betting", "gaming", "key-levels"], ["earth.options-draftkings", "earth.options-discretionary-xly"]),
    ("earth.keylevels-gamestop", "GME GameStop Key Levels", "GME", "single-stock", "Grapevine retail center", 32.934, -97.078, ["GME", "GameStop", "retail", "meme-stocks", "key-levels"], ["earth.options-gamestop", "earth.options-discretionary-xly"]),
    ("earth.keylevels-amc-entertainment", "AMC AMC Entertainment Key Levels", "AMC", "single-stock", "Leawood cinema center", 38.922, -94.616, ["AMC", "AMC Entertainment", "entertainment", "meme-stocks", "key-levels"], ["earth.options-amc-entertainment", "earth.options-discretionary-xly"]),
    ("earth.keylevels-carvana", "CVNA Carvana Key Levels", "CVNA", "single-stock", "Tempe ecommerce-auto center", 33.414, -111.943, ["CVNA", "Carvana", "used-cars", "consumer-credit", "key-levels"], ["earth.options-carvana", "earth.options-discretionary-xly"]),
    ("earth.keylevels-affirm", "AFRM Affirm Key Levels", "AFRM", "single-stock", "San Francisco consumer-credit center", 37.774, -122.419, ["AFRM", "Affirm", "fintech", "consumer-credit", "key-levels"], ["earth.options-affirm", "earth.options-financial-xlf"]),
    ("earth.keylevels-upstart", "UPST Upstart Key Levels", "UPST", "single-stock", "San Mateo consumer-credit center", 37.562, -122.325, ["UPST", "Upstart", "fintech", "consumer-credit", "key-levels"], ["earth.options-upstart", "earth.options-financial-xlf"]),
    ("earth.keylevels-c3ai", "AI C3.ai Key Levels", "AI", "single-stock", "Redwood City enterprise-AI center", 37.485, -122.236, ["AI", "C3.ai", "artificial-intelligence", "software", "key-levels"], ["earth.options-c3ai", "earth.options-technology-xlk"]),
    ("earth.keylevels-supermicro", "SMCI Super Micro Computer Key Levels", "SMCI", "single-stock", "San Jose AI-server center", 37.338, -121.895, ["SMCI", "Super Micro Computer", "AI-servers", "semiconductors", "key-levels"], ["earth.options-supermicro", "earth.options-semiconductor-smh"]),
    ("earth.keylevels-dell", "DELL Dell Technologies Key Levels", "DELL", "single-stock", "Round Rock computing center", 30.508, -97.678, ["DELL", "Dell Technologies", "AI-servers", "computing", "key-levels"], ["earth.options-dell", "earth.options-technology-xlk"]),
    ("earth.keylevels-arista-networks", "ANET Arista Networks Key Levels", "ANET", "single-stock", "Santa Clara networking center", 37.354, -121.955, ["ANET", "Arista Networks", "networking", "AI-infrastructure", "key-levels"], ["earth.options-arista-networks", "earth.options-technology-xlk"]),
    ("earth.keylevels-marvell", "MRVL Marvell Technology Key Levels", "MRVL", "single-stock", "Santa Clara semiconductor center", 37.354, -121.955, ["MRVL", "Marvell Technology", "semiconductors", "AI-infrastructure", "key-levels"], ["earth.options-marvell", "earth.options-semiconductor-smh"]),
    ("earth.keylevels-lam-research", "LRCX Lam Research Key Levels", "LRCX", "single-stock", "Fremont semiconductor-equipment center", 37.548, -121.988, ["LRCX", "Lam Research", "semiconductor-equipment", "AI", "key-levels"], ["earth.options-lam-research", "earth.options-semiconductor-smh"]),
    ("earth.keylevels-kla", "KLAC KLA Corp Key Levels", "KLAC", "single-stock", "Milpitas semiconductor-equipment center", 37.428, -121.907, ["KLAC", "KLA Corp", "semiconductor-equipment", "AI", "key-levels"], ["earth.options-kla", "earth.options-semiconductor-smh"]),
    ("earth.keylevels-applovin", "APP AppLovin Key Levels", "APP", "single-stock", "Palo Alto advertising-technology center", 37.441, -122.143, ["APP", "AppLovin", "advertising", "software", "key-levels"], ["earth.options-applovin", "earth.options-technology-xlk"]),
    ("earth.keylevels-take-two", "TTWO Take-Two Interactive Key Levels", "TTWO", "single-stock", "New York gaming center", 40.706, -74.011, ["TTWO", "Take-Two Interactive", "gaming", "entertainment", "key-levels"], ["earth.options-take-two", "earth.options-discretionary-xly"]),
    ("earth.keylevels-rivian", "RIVN Rivian Key Levels", "RIVN", "single-stock", "Irvine electric-vehicle center", 33.684, -117.826, ["RIVN", "Rivian", "electric-vehicles", "automobiles", "key-levels"], ["earth.options-rivian", "earth.options-discretionary-xly"]),
    ("earth.keylevels-lucid", "LCID Lucid Group Key Levels", "LCID", "single-stock", "Newark electric-vehicle center", 37.52, -122.03, ["LCID", "Lucid Group", "electric-vehicles", "automobiles", "key-levels"], ["earth.options-lucid", "earth.options-discretionary-xly"]),
    ("earth.keylevels-first-solar", "FSLR First Solar Key Levels", "FSLR", "single-stock", "Tempe solar center", 33.414, -111.943, ["FSLR", "First Solar", "solar", "renewable-energy", "key-levels"], ["earth.options-first-solar", "earth.options-energy-xle"]),
    ("earth.keylevels-enphase", "ENPH Enphase Energy Key Levels", "ENPH", "single-stock", "Fremont solar-electronics center", 37.548, -121.988, ["ENPH", "Enphase Energy", "solar", "renewable-energy", "key-levels"], ["earth.options-enphase", "earth.options-energy-xle"]),
    ("earth.keylevels-oklo", "OKLO Oklo Key Levels", "OKLO", "single-stock", "Santa Clara nuclear-energy center", 37.354, -121.955, ["OKLO", "Oklo", "nuclear-energy", "power", "key-levels"], ["earth.options-oklo", "earth.options-energy-xle"]),
    ("earth.keylevels-nuscale", "SMR NuScale Power Key Levels", "SMR", "single-stock", "Portland nuclear-energy center", 45.515, -122.678, ["SMR", "NuScale Power", "nuclear-energy", "power", "key-levels"], ["earth.options-nuscale", "earth.options-energy-xle"]),
    ("earth.keylevels-nano-nuclear", "NNE Nano Nuclear Energy Key Levels", "NNE", "single-stock", "New York nuclear-energy center", 40.706, -74.011, ["NNE", "Nano Nuclear Energy", "nuclear-energy", "power", "key-levels"], ["earth.options-nano-nuclear", "earth.options-energy-xle"]),
    ("earth.keylevels-ionq", "IONQ IonQ Key Levels", "IONQ", "single-stock", "College Park quantum-computing center", 38.98, -76.937, ["IONQ", "IonQ", "quantum-computing", "technology", "key-levels"], ["earth.options-ionq", "earth.options-technology-xlk"]),
    ("earth.keylevels-rigetti", "RGTI Rigetti Computing Key Levels", "RGTI", "single-stock", "Berkeley quantum-computing center", 37.871, -122.272, ["RGTI", "Rigetti Computing", "quantum-computing", "technology", "key-levels"], ["earth.options-rigetti", "earth.options-technology-xlk"]),
    ("earth.keylevels-dwave-quantum", "QBTS D-Wave Quantum Key Levels", "QBTS", "single-stock", "Burnaby quantum-computing center", 49.248, -122.98, ["QBTS", "D-Wave Quantum", "quantum-computing", "technology", "key-levels"], ["earth.options-dwave-quantum", "earth.options-technology-xlk"]),
    ("earth.keylevels-quantum-computing-inc", "QUBT Quantum Computing Inc Key Levels", "QUBT", "single-stock", "Hoboken quantum-computing center", 40.743, -74.032, ["QUBT", "Quantum Computing Inc", "quantum-computing", "technology", "key-levels"], ["earth.options-quantum-computing-inc", "earth.options-technology-xlk"]),
    ("earth.keylevels-ast-spacemobile", "ASTS AST SpaceMobile Key Levels", "ASTS", "single-stock", "Midland satellite-connectivity center", 31.997, -102.078, ["ASTS", "AST SpaceMobile", "satellites", "communications", "key-levels"], ["earth.options-ast-spacemobile", "earth.options-technology-xlk"]),
    ("earth.keylevels-rocket-lab", "RKLB Rocket Lab Key Levels", "RKLB", "single-stock", "Long Beach space-launch center", 33.77, -118.193, ["RKLB", "Rocket Lab", "space", "launch-services", "key-levels"], ["earth.options-rocket-lab", "earth.options-technology-xlk"]),
    ("earth.keylevels-intuitive-machines", "LUNR Intuitive Machines Key Levels", "LUNR", "single-stock", "Houston lunar-exploration center", 29.76, -95.363, ["LUNR", "Intuitive Machines", "space", "lunar-exploration", "key-levels"], ["earth.options-intuitive-machines", "earth.options-technology-xlk"]),
    ("earth.keylevels-plug-power", "PLUG Plug Power Key Levels", "PLUG", "single-stock", "Latham hydrogen center", 42.73, -73.78, ["PLUG", "Plug Power", "hydrogen", "renewable-energy", "key-levels"], ["earth.options-plug-power", "earth.options-energy-xle"]),
    ("earth.keylevels-fuelcell", "FCEL FuelCell Energy Key Levels", "FCEL", "single-stock", "Danbury fuel-cell center", 41.394, -73.454, ["FCEL", "FuelCell Energy", "hydrogen", "renewable-energy", "key-levels"], ["earth.options-fuelcell", "earth.options-energy-xle"]),
]

OPTIONS_SPECS = [
    ("earth.options-sp500-spy", "SPY Options Positioning", "SPY", "equity-index", "New York financial center", 40.706, -74.011, ["SPY", "stocks", "volatility"], ["earth.keylevels-sp500", "earth.keylevels-vix"]),
    ("earth.options-nasdaq-qqq", "QQQ Options Positioning", "QQQ", "equity-index", "New York financial center", 40.706, -74.011, ["QQQ", "technology", "volatility"], ["earth.keylevels-nasdaq", "earth.google-news-semiconductor-technology"]),
    ("earth.options-russell-iwm", "IWM Options Positioning", "IWM", "equity-index", "New York financial center", 40.706, -74.011, ["small-caps", "stocks", "volatility"], ["earth.keylevels-sp500"]),
    ("earth.options-dow-dia", "DIA Options Positioning", "DIA", "equity-index", "New York financial center", 40.706, -74.011, ["Dow", "stocks", "volatility"], ["earth.keylevels-sp500"]),
    ("earth.options-gold-gld", "GLD Options Positioning", "GLD", "metals-commodity", "New York financial center", 40.706, -74.011, ["gold", "metals", "volatility"], ["earth.keylevels-gold", "earth.yahoo-news-gold"]),
    ("earth.options-silver-slv", "SLV Options Positioning", "SLV", "metals-commodity", "New York financial center", 40.706, -74.011, ["silver", "metals", "volatility"], ["earth.keylevels-silver"]),
    ("earth.options-crude-uso", "USO Options Positioning", "USO", "energy-commodity", "New York financial center", 40.706, -74.011, ["crude-oil", "energy", "volatility"], ["earth.keylevels-wti-crude", "earth.yahoo-news-crude-oil"]),
    ("earth.options-natural-gas-ung", "UNG Options Positioning", "UNG", "energy-commodity", "New York financial center", 40.706, -74.011, ["natural-gas", "energy", "volatility"], ["earth.keylevels-natural-gas"]),
    ("earth.options-energy-xle", "XLE Options Positioning", "XLE", "energy-equity", "New York financial center", 40.706, -74.011, ["energy-stocks", "oil", "volatility"], ["earth.google-news-energy-commodities", "earth.keylevels-wti-crude"]),
    ("earth.options-financial-xlf", "XLF Options Positioning", "XLF", "financial-equity", "New York financial center", 40.706, -74.011, ["banks", "rates", "volatility"], ["earth.google-news-central-banks-rates"]),
    ("earth.options-technology-xlk", "XLK Options Positioning", "XLK", "technology-equity", "New York financial center", 40.706, -74.011, ["technology", "semiconductors", "volatility"], ["earth.google-news-semiconductor-technology"]),
    ("earth.options-vix", "VIX Options Positioning", "^VIX", "volatility-index", "Chicago Board Options Exchange", 41.876, -87.632, ["VIX", "volatility", "hedging"], ["earth.keylevels-vix", "earth.options-sp500-spy"]),
    ("earth.options-treasury-tlt", "TLT Treasury Bond Options Positioning", "TLT", "rates", "New York financial center", 40.706, -74.011, ["Treasuries","interest-rates","bonds","volatility"], ["earth.keylevels-us-10y","earth.fred-dgs10","earth.treasury-yield-curve"]),
    ("earth.options-corporate-lqd", "LQD Corporate Bond Options Positioning", "LQD", "credit", "New York financial center", 40.706, -74.011, ["investment-grade","credit","bonds","volatility"], ["earth.fred-bamlc0a0cm","earth.options-treasury-tlt"]),
    ("earth.options-highyield-hyg", "HYG High-Yield Bond Options Positioning", "HYG", "credit", "New York financial center", 40.706, -74.011, ["high-yield","credit","risk-appetite","volatility"], ["earth.fred-bamlh0a0hym2","earth.keylevels-sp500"]),
    ("earth.options-emerging-eem", "EEM Emerging Markets Options Positioning", "EEM", "equity-index", "New York financial center", 40.706, -74.011, ["emerging-markets","stocks","China","volatility"], ["earth.google-news-asia-pacific-markets","earth.fred-dtwexbgs"]),
    ("earth.options-developed-efa", "EFA Developed Markets Options Positioning", "EFA", "equity-index", "New York financial center", 40.706, -74.011, ["developed-markets","stocks","Europe","Japan"], ["earth.google-news-europe-markets","earth.google-news-asia-pacific-markets"]),
    ("earth.options-china-fxi", "FXI China Large-Cap Options Positioning", "FXI", "equity-index", "Hong Kong financial center", 22.319, 114.169, ["China","stocks","Asia-Pacific","volatility"], ["earth.scmp-china-news","earth.fred-dexchus"]),
    ("earth.options-brazil-ewz", "EWZ Brazil Options Positioning", "EWZ", "equity-index", "Sao Paulo financial center", -23.550, -46.633, ["Brazil","stocks","commodities","volatility"], ["earth.g1-brazil-economy-news","earth.fred-dexbzus"]),
    ("earth.options-japan-ewj", "EWJ Japan Options Positioning", "EWJ", "equity-index", "Tokyo financial center", 35.676, 139.650, ["Japan","stocks","yen","volatility"], ["earth.keylevels-dollar-yen","earth.nhk-japan-news"]),
    ("earth.options-oil-services-oih", "OIH Oil Services Options Positioning", "OIH", "energy-equity", "New York financial center", 40.706, -74.011, ["oil-services","energy","crude-oil","volatility"], ["earth.keylevels-wti-crude","earth.oilprice-energy-news"]),
    ("earth.options-oil-exploration-xop", "XOP Oil Exploration Options Positioning", "XOP", "energy-equity", "New York financial center", 40.706, -74.011, ["oil-exploration","energy","crude-oil","volatility"], ["earth.keylevels-wti-crude","earth.options-energy-xle"]),
    ("earth.options-utilities-xlu", "XLU Utilities Options Positioning", "XLU", "utilities-equity", "New York financial center", 40.706, -74.011, ["utilities","power","rates","volatility"], ["earth.wri-power-plants","earth.keylevels-us-10y"]),
    ("earth.options-staples-xlp", "XLP Consumer Staples Options Positioning", "XLP", "consumer-equity", "New York financial center", 40.706, -74.011, ["consumer-staples","inflation","retail","volatility"], ["earth.fred-cpiaucsl","earth.fred-rsafs"]),
    ("earth.options-healthcare-xlv", "XLV Healthcare Options Positioning", "XLV", "healthcare-equity", "New York financial center", 40.706, -74.011, ["healthcare","pharmaceuticals","stocks","volatility"], ["earth.keylevels-sp500"]),
    ("earth.options-semiconductor-smh", "SMH Semiconductor Options Positioning", "SMH", "technology-equity", "New York financial center", 40.706, -74.011, ["semiconductors","technology","AI","volatility"], ["earth.google-news-semiconductor-technology","earth.keylevels-nasdaq"]),
    ("earth.options-semiconductor-soxx", "SOXX Semiconductor Options Positioning", "SOXX", "technology-equity", "New York financial center", 40.706, -74.011, ["semiconductors","technology","AI","volatility"], ["earth.options-semiconductor-smh","earth.google-news-semiconductor-technology"]),
    ("earth.options-biotech-xbi", "XBI Biotech Options Positioning", "XBI", "healthcare-equity", "New York financial center", 40.706, -74.011, ["biotech","healthcare","risk-appetite","volatility"], ["earth.options-healthcare-xlv"]),
    ("earth.options-regional-banks-kre", "KRE Regional Bank Options Positioning", "KRE", "financial-equity", "New York financial center", 40.706, -74.011, ["regional-banks","credit","rates","volatility"], ["earth.options-financial-xlf","earth.fred-bamlc0a0cm"]),
    ("earth.options-nvidia", "NVDA Options Positioning", "NVDA", "single-stock", "Santa Clara technology center", 37.354, -121.955, ["NVIDIA","semiconductors","AI","volatility"], ["earth.options-semiconductor-smh","earth.google-news-semiconductor-technology"], "#a3e635"),
    ("earth.options-apple", "AAPL Options Positioning", "AAPL", "single-stock", "Cupertino technology center", 37.322, -122.032, ["Apple","technology","consumer","volatility"], ["earth.options-technology-xlk","earth.keylevels-nasdaq"], "#a3e635"),
    ("earth.options-microsoft", "MSFT Options Positioning", "MSFT", "single-stock", "Redmond technology center", 47.674, -122.121, ["Microsoft","technology","AI","cloud","volatility"], ["earth.options-technology-xlk","earth.keylevels-nasdaq"], "#a3e635"),
    ("earth.options-amazon", "AMZN Options Positioning", "AMZN", "single-stock", "Seattle technology center", 47.606, -122.332, ["Amazon","e-commerce","cloud","logistics","volatility"], ["earth.freightwaves-logistics-news","earth.options-technology-xlk"], "#a3e635"),
    ("earth.options-meta", "META Options Positioning", "META", "single-stock", "Menlo Park technology center", 37.453, -122.181, ["Meta","technology","advertising","AI","volatility"], ["earth.options-technology-xlk","earth.keylevels-nasdaq"], "#a3e635"),
    ("earth.options-alphabet", "GOOGL Options Positioning", "GOOGL", "single-stock", "Mountain View technology center", 37.422, -122.084, ["Alphabet","Google","technology","advertising","AI","volatility"], ["earth.options-technology-xlk","earth.keylevels-nasdaq"], "#a3e635"),
    ("earth.options-tesla", "TSLA Options Positioning", "TSLA", "single-stock", "Austin technology center", 30.267, -97.743, ["Tesla","electric-vehicles","energy","volatility"], ["earth.options-technology-xlk","earth.google-news-energy-commodities"], "#a3e635"),
    ("earth.options-amd", "AMD Options Positioning", "AMD", "single-stock", "Santa Clara technology center", 37.354, -121.955, ["AMD","semiconductors","AI","volatility"], ["earth.options-semiconductor-smh","earth.google-news-semiconductor-technology"], "#a3e635"),
    ("earth.options-broadcom", "AVGO Options Positioning", "AVGO", "single-stock", "Palo Alto technology center", 37.441, -122.143, ["Broadcom","semiconductors","AI","networking","volatility"], ["earth.options-semiconductor-smh","earth.google-news-semiconductor-technology"], "#a3e635"),
    ("earth.options-jpmorgan", "JPM Options Positioning", "JPM", "single-stock", "New York financial center", 40.706, -74.011, ["JPMorgan","banks","credit","rates","volatility"], ["earth.options-financial-xlf","earth.fred-bamlc0a0cm"], "#a3e635"),
    ("earth.options-exxon", "XOM Options Positioning", "XOM", "single-stock", "Houston energy center", 29.760, -95.369, ["Exxon","oil","energy","volatility"], ["earth.options-energy-xle","earth.keylevels-wti-crude"], "#a3e635"),
    ("earth.options-chevron", "CVX Options Positioning", "CVX", "single-stock", "Houston energy center", 29.760, -95.369, ["Chevron","oil","energy","volatility"], ["earth.options-energy-xle","earth.keylevels-wti-crude"], "#a3e635"),
    ("earth.options-coinbase", "COIN Options Positioning", "COIN", "single-stock", "San Francisco financial center", 37.774, -122.419, ["Coinbase","crypto","Bitcoin","volatility"], ["earth.keylevels-bitcoin","earth.deribit-bitcoin-options"], "#a3e635"),
    ("earth.options-microstrategy", "MSTR Options Positioning", "MSTR", "single-stock", "Tysons technology center", 38.918, -77.231, ["MicroStrategy","Bitcoin","crypto","volatility"], ["earth.keylevels-bitcoin","earth.deribit-bitcoin-options"], "#a3e635"),
    ("earth.options-industrials-xli", "XLI Options Positioning", "XLI", "industrial-equity", "New York financial center", 40.706, -74.011, ['industrials','infrastructure','manufacturing','volatility'], ["earth.keylevels-industrials-xli", "earth.options-sp500-spy"], "#a3e635"),
    ("earth.options-discretionary-xly", "XLY Options Positioning", "XLY", "consumer-equity", "New York financial center", 40.706, -74.011, ['consumer-discretionary','retail','consumer-demand','volatility'], ["earth.keylevels-discretionary-xly", "earth.options-sp500-spy"], "#a3e635"),
    ("earth.options-communication-xlc", "XLC Options Positioning", "XLC", "technology-equity", "New York financial center", 40.706, -74.011, ['communication-services','advertising','media','volatility'], ["earth.keylevels-communication-xlc", "earth.options-sp500-spy"], "#a3e635"),
    ("earth.options-materials-xlb", "XLB Options Positioning", "XLB", "materials-equity", "New York financial center", 40.706, -74.011, ['materials','chemicals','metals','construction','volatility'], ["earth.keylevels-materials-xlb", "earth.options-sp500-spy"], "#a3e635"),
    ("earth.options-realestate-xlre", "XLRE Options Positioning", "XLRE", "realestate-equity", "New York financial center", 40.706, -74.011, ['real-estate','REITs','rates','property','volatility'], ["earth.keylevels-realestate-xlre", "earth.options-sp500-spy"], "#a3e635"),
    ("earth.options-goldminers-gdx", "GDX Options Positioning", "GDX", "metals-equity", "New York financial center", 40.706, -74.011, ['gold-miners','gold','mining','volatility'], ["earth.keylevels-goldminers-gdx", "earth.options-sp500-spy"], "#a3e635"),
    ("earth.options-silverminers-sil", "SIL Options Positioning", "SIL", "metals-equity", "New York financial center", 40.706, -74.011, ['silver-miners','silver','mining','volatility'], ["earth.keylevels-silverminers-sil", "earth.options-sp500-spy"], "#a3e635"),
    ("earth.options-uranium-ura", "URA Options Positioning", "URA", "energy-equity", "New York financial center", 40.706, -74.011, ['uranium','nuclear','energy-security','mining','volatility'], ["earth.keylevels-uranium-ura", "earth.options-sp500-spy"], "#a3e635"),
    ("earth.options-copperminers-copx", "COPX Options Positioning", "COPX", "metals-equity", "New York financial center", 40.706, -74.011, ['copper-miners','copper','mining','electrification','volatility'], ["earth.keylevels-copperminers-copx", "earth.options-sp500-spy"], "#a3e635"),
    ("earth.options-bitcoin-ibit", "IBIT Options Positioning", "IBIT", "crypto", "New York financial center", 40.706, -74.011, ['Bitcoin','crypto-ETF','liquidity','volatility'], ["earth.keylevels-bitcoin-ibit", "earth.options-sp500-spy"], "#a3e635"),
    ("earth.options-ethereum-etha", "ETHA Options Positioning", "ETHA", "crypto", "New York financial center", 40.706, -74.011, ['Ethereum','crypto-ETF','liquidity','volatility'], ["earth.keylevels-ethereum-etha", "earth.options-sp500-spy"], "#a3e635"),
    ("earth.options-euro-fxe", "FXE Options Positioning", "FXE", "fx", "New York financial center", 40.706, -74.011, ['euro','dollar','currency-ETF','volatility'], ["earth.keylevels-euro-fxe", "earth.options-sp500-spy"], "#a3e635"),
    ("earth.options-yen-fxy", "FXY Options Positioning", "FXY", "fx", "New York financial center", 40.706, -74.011, ['yen','dollar','currency-ETF','volatility'], ["earth.keylevels-yen-fxy", "earth.options-sp500-spy"], "#a3e635"),
    ("earth.options-palantir", "PLTR Options Positioning", "PLTR", "single-stock", "Denver technology center", 39.739, -104.990, ['Palantir','AI','defense-technology','software','volatility'], ["earth.keylevels-palantir", "earth.options-sp500-spy"], "#a3e635"),
    ("earth.options-netflix", "NFLX Options Positioning", "NFLX", "single-stock", "Los Gatos technology center", 37.235, -121.962, ['Netflix','streaming','advertising','consumer','volatility'], ["earth.keylevels-netflix", "earth.options-sp500-spy"], "#a3e635"),
    ("earth.options-oracle", "ORCL Options Positioning", "ORCL", "single-stock", "Austin technology center", 30.267, -97.743, ['Oracle','cloud','enterprise-software','AI','volatility'], ["earth.keylevels-oracle", "earth.options-sp500-spy"], "#a3e635"),
    ("earth.options-micron", "MU Options Positioning", "MU", "single-stock", "Boise technology center", 43.615, -116.202, ['Micron','memory','semiconductors','AI','volatility'], ["earth.keylevels-micron", "earth.options-sp500-spy"], "#a3e635"),
    ("earth.options-robinhood", "HOOD Options Positioning", "HOOD", "single-stock", "Menlo Park technology center", 37.453, -122.181, ['Robinhood','retail-trading','crypto','brokerage','volatility'], ["earth.keylevels-robinhood", "earth.options-sp500-spy"], "#a3e635"),
    ("earth.options-visa", "V Visa Options Positioning", "V", "single-stock", "Foster City payments center", 37.558, -122.271, ['V','Visa','payments','financials','volatility'], ["earth.keylevels-visa", "earth.options-financial-xlf"], "#a3e635"),
    ("earth.options-mastercard", "MA Mastercard Options Positioning", "MA", "single-stock", "Purchase payments center", 41.040, -73.715, ['MA','Mastercard','payments','financials','volatility'], ["earth.keylevels-mastercard", "earth.options-financial-xlf"], "#a3e635"),
    ("earth.options-costco", "COST Costco Options Positioning", "COST", "single-stock", "Issaquah retail center", 47.530, -122.033, ['COST','Costco','retail','consumer-staples','volatility'], ["earth.keylevels-costco", "earth.options-staples-xlp"], "#a3e635"),
    ("earth.options-unitedhealth", "UNH UnitedHealth Options Positioning", "UNH", "single-stock", "Minnetonka healthcare center", 44.913, -93.503, ['UNH','UnitedHealth','healthcare','insurance','volatility'], ["earth.keylevels-unitedhealth", "earth.options-healthcare-xlv"], "#a3e635"),
    ("earth.options-johnson-johnson", "JNJ Johnson & Johnson Options Positioning", "JNJ", "single-stock", "New Brunswick healthcare center", 40.487, -74.444, ['JNJ','Johnson & Johnson','healthcare','pharmaceuticals','volatility'], ["earth.keylevels-johnson-johnson", "earth.options-healthcare-xlv"], "#a3e635"),
    ("earth.options-home-depot", "HD Home Depot Options Positioning", "HD", "single-stock", "Atlanta retail center", 33.750, -84.388, ['HD','Home Depot','retail','housing','volatility'], ["earth.keylevels-home-depot", "earth.options-discretionary-xly"], "#a3e635"),
    ("earth.options-procter-gamble", "PG Procter & Gamble Options Positioning", "PG", "single-stock", "Cincinnati consumer center", 39.103, -84.512, ['PG','Procter & Gamble','consumer-staples','household-products','volatility'], ["earth.keylevels-procter-gamble", "earth.options-staples-xlp"], "#a3e635"),
    ("earth.options-abbvie", "ABBV AbbVie Options Positioning", "ABBV", "single-stock", "North Chicago pharmaceutical center", 42.325, -87.841, ['ABBV','AbbVie','pharmaceuticals','healthcare','volatility'], ["earth.keylevels-abbvie", "earth.options-healthcare-xlv"], "#a3e635"),
    ("earth.options-bank-of-america", "BAC Bank of America Options Positioning", "BAC", "single-stock", "Charlotte banking center", 35.227, -80.843, ['BAC','Bank of America','banks','credit','volatility'], ["earth.keylevels-bank-of-america", "earth.options-financial-xlf"], "#a3e635"),
    ("earth.options-coca-cola", "KO Coca-Cola Options Positioning", "KO", "single-stock", "Atlanta consumer center", 33.750, -84.388, ['KO','Coca-Cola','consumer-staples','beverages','volatility'], ["earth.keylevels-coca-cola", "earth.options-staples-xlp"], "#a3e635"),
    ("earth.options-pepsico", "PEP PepsiCo Options Positioning", "PEP", "single-stock", "Purchase consumer center", 41.040, -73.715, ['PEP','PepsiCo','consumer-staples','beverages','volatility'], ["earth.keylevels-pepsico", "earth.options-staples-xlp"], "#a3e635"),
    ("earth.options-merck", "MRK Merck Options Positioning", "MRK", "single-stock", "Kenilworth pharmaceutical center", 40.676, -74.290, ['MRK','Merck','pharmaceuticals','healthcare','volatility'], ["earth.keylevels-merck", "earth.options-healthcare-xlv"], "#a3e635"),
    ("earth.options-adobe", "ADBE Adobe Options Positioning", "ADBE", "single-stock", "San Jose technology center", 37.338, -121.895, ['ADBE','Adobe','software','AI','volatility'], ["earth.keylevels-adobe", "earth.options-technology-xlk"], "#a3e635"),
    ("earth.options-salesforce", "CRM Salesforce Options Positioning", "CRM", "single-stock", "San Francisco technology center", 37.774, -122.419, ['CRM','Salesforce','software','cloud','volatility'], ["earth.keylevels-salesforce", "earth.options-technology-xlk"], "#a3e635"),
    ("earth.options-cisco", "CSCO Cisco Options Positioning", "CSCO", "single-stock", "San Jose technology center", 37.338, -121.895, ['CSCO','Cisco','networking','technology','volatility'], ["earth.keylevels-cisco", "earth.options-technology-xlk"], "#a3e635"),
    ("earth.options-mcdonalds", "MCD McDonalds Options Positioning", "MCD", "single-stock", "Chicago restaurant center", 41.878, -87.632, ['MCD','McDonalds','restaurants','consumer','volatility'], ["earth.keylevels-mcdonalds", "earth.options-discretionary-xly"], "#a3e635"),
    ("earth.options-wells-fargo", "WFC Wells Fargo Options Positioning", "WFC", "single-stock", "San Francisco banking center", 37.774, -122.419, ['WFC','Wells Fargo','banks','credit','volatility'], ["earth.keylevels-wells-fargo", "earth.options-financial-xlf"], "#a3e635"),
    ("earth.options-thermo-fisher", "TMO Thermo Fisher Options Positioning", "TMO", "single-stock", "Waltham life-sciences center", 42.376, -71.248, ['TMO','Thermo Fisher','life-sciences','healthcare','volatility'], ["earth.keylevels-thermo-fisher", "earth.options-healthcare-xlv"], "#a3e635"),
    ("earth.options-accenture", "ACN Accenture Options Positioning", "ACN", "single-stock", "Dublin professional-services center", 53.349, -6.260, ['ACN','Accenture','consulting','enterprise-services','volatility'], ["earth.keylevels-accenture", "earth.options-technology-xlk"], "#a3e635"),
    ("earth.options-danaher", "DHR Danaher Options Positioning", "DHR", "single-stock", "Washington life-sciences center", 38.907, -77.036, ['DHR','Danaher','life-sciences','healthcare','volatility'], ["earth.keylevels-danaher", "earth.options-healthcare-xlv"], "#a3e635"),
    ("earth.options-linde", "LIN Linde Options Positioning", "LIN", "single-stock", "Guildford industrial-gases center", 51.236, -0.570, ['LIN','Linde','industrial-gases','materials','volatility'], ["earth.keylevels-linde", "earth.options-materials-xlb"], "#a3e635"),
    ("earth.options-nextera", "NEE NextEra Energy Options Positioning", "NEE", "single-stock", "Juno Beach utility center", 26.889, -80.057, ['NEE','NextEra Energy','utilities','renewable-energy','volatility'], ["earth.keylevels-nextera", "earth.options-utilities-xlu"], "#a3e635"),
    ("earth.options-philip-morris", "PM Philip Morris Options Positioning", "PM", "single-stock", "New York consumer center", 40.706, -74.011, ['PM','Philip Morris','consumer-staples','tobacco','volatility'], ["earth.keylevels-philip-morris", "earth.options-staples-xlp"], "#a3e635"),
    ("earth.options-texas-instruments", "TXN Texas Instruments Options Positioning", "TXN", "single-stock", "Dallas semiconductor center", 32.776, -96.797, ['TXN','Texas Instruments','semiconductors','analog-chips','volatility'], ["earth.keylevels-texas-instruments", "earth.options-semiconductor-smh"], "#a3e635"),
    ("earth.options-ups", "UPS UPS Options Positioning", "UPS", "single-stock", "Atlanta logistics center", 33.750, -84.388, ['UPS','UPS','logistics','shipping','volatility'], ["earth.keylevels-ups", "earth.options-industrials-xli"], "#a3e635"),
    ("earth.options-rtx", "RTX RTX Options Positioning", "RTX", "single-stock", "Arlington aerospace-defense center", 38.881, -77.104, ['RTX','RTX','aerospace','defense','volatility'], ["earth.keylevels-rtx", "earth.options-industrials-xli"], "#a3e635"),
    ("earth.options-honeywell", "HON Honeywell Options Positioning", "HON", "single-stock", "Charlotte industrial center", 35.227, -80.843, ['HON','Honeywell','industrials','automation','volatility'], ["earth.keylevels-honeywell", "earth.options-industrials-xli"], "#a3e635"),
    ("earth.options-lowes", "LOW Lowes Options Positioning", "LOW", "single-stock", "Mooresville retail center", 35.584, -80.810, ['LOW','Lowes','retail','housing','volatility'], ["earth.keylevels-lowes", "earth.options-discretionary-xly"], "#a3e635"),
    ("earth.options-ibm", "IBM IBM Options Positioning", "IBM", "single-stock", "Armonk technology center", 41.126, -73.714, ['IBM','IBM','enterprise-software','AI','volatility'], ["earth.keylevels-ibm", "earth.options-technology-xlk"], "#a3e635"),
    ("earth.options-qualcomm", "QCOM Qualcomm Options Positioning", "QCOM", "single-stock", "San Diego semiconductor center", 32.715, -117.161, ['QCOM','Qualcomm','semiconductors','wireless','volatility'], ["earth.keylevels-qualcomm", "earth.options-semiconductor-smh"], "#a3e635"),
    ("earth.options-amgen", "AMGN Amgen Options Positioning", "AMGN", "single-stock", "Thousand Oaks biotech center", 34.170, -118.837, ['AMGN','Amgen','biotech','pharmaceuticals','volatility'], ["earth.keylevels-amgen", "earth.options-biotech-xbi"], "#a3e635"),
    ("earth.options-caterpillar", "CAT Caterpillar Options Positioning", "CAT", "single-stock", "Irving industrial center", 32.814, -96.949, ['CAT','Caterpillar','machinery','construction','volatility'], ["earth.keylevels-caterpillar", "earth.options-industrials-xli"], "#a3e635"),
    ("earth.options-ge-aerospace", "GE GE Aerospace Options Positioning", "GE", "single-stock", "Cincinnati aerospace center", 39.103, -84.512, ['GE','GE Aerospace','aerospace','industrials','volatility'], ["earth.keylevels-ge-aerospace", "earth.options-industrials-xli"], "#a3e635"),
    ("earth.options-starbucks", "SBUX Starbucks Options Positioning", "SBUX", "single-stock", "Seattle restaurant center", 47.606, -122.332, ['SBUX','Starbucks','restaurants','consumer','volatility'], ["earth.keylevels-starbucks", "earth.options-discretionary-xly"], "#a3e635"),
    ("earth.options-deere", "DE Deere Options Positioning", "DE", "single-stock", "Moline machinery center", 41.506, -90.515, ['DE','Deere','agriculture','machinery','volatility'], ["earth.keylevels-deere", "earth.options-industrials-xli"], "#a3e635"),
    ("earth.options-lockheed-martin", "LMT Lockheed Martin Options Positioning", "LMT", "single-stock", "Bethesda defense center", 38.984, -77.094, ['LMT','Lockheed Martin','defense','aerospace','volatility'], ["earth.keylevels-lockheed-martin", "earth.options-industrials-xli"], "#a3e635"),
    ("earth.options-booking", "BKNG Booking Holdings Options Positioning", "BKNG", "single-stock", "Norwalk travel center", 41.117, -73.408, ['BKNG','Booking Holdings','travel','consumer','volatility'], ["earth.keylevels-booking", "earth.options-discretionary-xly"], "#a3e635"),
    ("earth.options-intuitive-surgical", "ISRG Intuitive Surgical Options Positioning", "ISRG", "single-stock", "Sunnyvale medical-device center", 37.368, -122.036, ['ISRG','Intuitive Surgical','medical-devices','healthcare','volatility'], ["earth.keylevels-intuitive-surgical", "earth.options-healthcare-xlv"], "#a3e635"),
    ("earth.options-servicenow", "NOW ServiceNow Options Positioning", "NOW", "single-stock", "Santa Clara software center", 37.354, -121.955, ['NOW','ServiceNow','software','cloud','volatility'], ["earth.keylevels-servicenow", "earth.options-technology-xlk"], "#a3e635"),
    ("earth.options-intuit", "INTU Intuit Options Positioning", "INTU", "single-stock", "Mountain View software center", 37.422, -122.084, ['INTU','Intuit','software','fintech','volatility'], ["earth.keylevels-intuit", "earth.options-technology-xlk"], "#a3e635"),
    ("earth.options-total-market-vti", "VTI Vanguard Total Stock Market ETF Options Positioning", "VTI", "broad-equity-etf", "New York financial center", 40.706, -74.011, ['VTI','Vanguard Total Stock Market ETF','total-market','US-equities','volatility'], ["earth.keylevels-total-market-vti", "earth.options-sp500-spy"], "#a3e635"),
    ("earth.options-sp500-voo", "VOO Vanguard S&P 500 ETF Options Positioning", "VOO", "broad-equity-etf", "New York financial center", 40.706, -74.011, ['VOO','Vanguard S&P 500 ETF','S&P-500','US-equities','volatility'], ["earth.keylevels-sp500-voo", "earth.options-sp500-spy"], "#a3e635"),
    ("earth.options-sp500-ivv", "IVV iShares Core S&P 500 ETF Options Positioning", "IVV", "broad-equity-etf", "New York financial center", 40.706, -74.011, ['IVV','iShares Core S&P 500 ETF','S&P-500','US-equities','volatility'], ["earth.keylevels-sp500-ivv", "earth.options-sp500-spy"], "#a3e635"),
    ("earth.options-midcap-mdy", "MDY SPDR S&P MidCap 400 ETF Options Positioning", "MDY", "midcap-equity-etf", "New York financial center", 40.706, -74.011, ['MDY','SPDR S&P MidCap 400 ETF','mid-cap','US-equities','volatility'], ["earth.keylevels-midcap-mdy", "earth.options-russell-iwm"], "#a3e635"),
    ("earth.options-smallcap-ijr", "IJR iShares Core S&P Small-Cap ETF Options Positioning", "IJR", "smallcap-equity-etf", "New York financial center", 40.706, -74.011, ['IJR','iShares Core S&P Small-Cap ETF','small-cap','US-equities','volatility'], ["earth.keylevels-smallcap-ijr", "earth.options-russell-iwm"], "#a3e635"),
    ("earth.options-midcap-ijh", "IJH iShares Core S&P Mid-Cap ETF Options Positioning", "IJH", "midcap-equity-etf", "New York financial center", 40.706, -74.011, ['IJH','iShares Core S&P Mid-Cap ETF','mid-cap','US-equities','volatility'], ["earth.keylevels-midcap-ijh", "earth.options-russell-iwm"], "#a3e635"),
    ("earth.options-russell1000-iwb", "IWB iShares Russell 1000 ETF Options Positioning", "IWB", "broad-equity-etf", "New York financial center", 40.706, -74.011, ['IWB','iShares Russell 1000 ETF','Russell-1000','US-equities','volatility'], ["earth.keylevels-russell1000-iwb", "earth.options-sp500-spy"], "#a3e635"),
    ("earth.options-growth-iwf", "IWF iShares Russell 1000 Growth ETF Options Positioning", "IWF", "growth-equity-etf", "New York financial center", 40.706, -74.011, ['IWF','iShares Russell 1000 Growth ETF','growth-stocks','US-equities','volatility'], ["earth.keylevels-growth-iwf", "earth.options-nasdaq-qqq"], "#a3e635"),
    ("earth.options-dividend-dvy", "DVY iShares Select Dividend ETF Options Positioning", "DVY", "dividend-equity-etf", "New York financial center", 40.706, -74.011, ['DVY','iShares Select Dividend ETF','dividends','value-stocks','volatility'], ["earth.keylevels-dividend-dvy", "earth.options-sp500-spy"], "#a3e635"),
    ("earth.options-dividend-schd", "SCHD Schwab US Dividend Equity ETF Options Positioning", "SCHD", "dividend-equity-etf", "New York financial center", 40.706, -74.011, ['SCHD','Schwab US Dividend Equity ETF','dividends','quality-stocks','volatility'], ["earth.keylevels-dividend-schd", "earth.options-sp500-spy"], "#a3e635"),
    ("earth.options-dividend-vig", "VIG Vanguard Dividend Appreciation ETF Options Positioning", "VIG", "dividend-equity-etf", "New York financial center", 40.706, -74.011, ['VIG','Vanguard Dividend Appreciation ETF','dividend-growth','quality-stocks','volatility'], ["earth.keylevels-dividend-vig", "earth.options-sp500-spy"], "#a3e635"),
    ("earth.options-short-treasury-shy", "SHY iShares 1-3 Year Treasury ETF Options Positioning", "SHY", "treasury-etf", "New York financial center", 40.706, -74.011, ['SHY','iShares 1-3 Year Treasury ETF','Treasuries','front-end-rates','volatility'], ["earth.keylevels-short-treasury-shy", "earth.options-treasury-tlt"], "#a3e635"),
    ("earth.options-tips-tip", "TIP iShares TIPS Bond ETF Options Positioning", "TIP", "inflation-bond-etf", "New York financial center", 40.706, -74.011, ['TIP','iShares TIPS Bond ETF','TIPS','inflation','real-rates','volatility'], ["earth.keylevels-tips-tip", "earth.options-treasury-tlt"], "#a3e635"),
    ("earth.options-aggregate-agg", "AGG iShares Core US Aggregate Bond ETF Options Positioning", "AGG", "bond-etf", "New York financial center", 40.706, -74.011, ['AGG','iShares Core US Aggregate Bond ETF','bonds','interest-rates','volatility'], ["earth.keylevels-aggregate-agg", "earth.options-treasury-tlt"], "#a3e635"),
    ("earth.options-total-bond-bnd", "BND Vanguard Total Bond Market ETF Options Positioning", "BND", "bond-etf", "New York financial center", 40.706, -74.011, ['BND','Vanguard Total Bond Market ETF','bonds','interest-rates','volatility'], ["earth.keylevels-total-bond-bnd", "earth.options-treasury-tlt"], "#a3e635"),
    ("earth.options-municipal-mub", "MUB iShares National Muni Bond ETF Options Positioning", "MUB", "municipal-bond-etf", "New York financial center", 40.706, -74.011, ['MUB','iShares National Muni Bond ETF','municipal-bonds','interest-rates','volatility'], ["earth.keylevels-municipal-mub", "earth.options-treasury-tlt"], "#a3e635"),
    ("earth.options-pound-fxb", "FXB Invesco CurrencyShares British Pound ETF Options Positioning", "FXB", "currency-etf", "New York financial center", 40.706, -74.011, ['FXB','Invesco CurrencyShares British Pound ETF','British-pound','FX','dollar','volatility'], ["earth.keylevels-pound-fxb", "earth.options-euro-fxe"], "#a3e635"),
    ("earth.options-franc-fxf", "FXF Invesco CurrencyShares Swiss Franc ETF Options Positioning", "FXF", "currency-etf", "New York financial center", 40.706, -74.011, ['FXF','Invesco CurrencyShares Swiss Franc ETF','Swiss-franc','FX','safe-haven','volatility'], ["earth.keylevels-franc-fxf", "earth.options-euro-fxe"], "#a3e635"),
    ("earth.options-metals-mining-xme", "XME SPDR Metals and Mining ETF Options Positioning", "XME", "metals-mining-etf", "New York financial center", 40.706, -74.011, ['XME','SPDR Metals and Mining ETF','metals','mining','commodities','volatility'], ["earth.keylevels-metals-mining-xme", "earth.options-copperminers-copx"], "#a3e635"),
    ("earth.options-rare-earth-remx", "REMX VanEck Rare Earth Strategic Metals ETF Options Positioning", "REMX", "strategic-metals-etf", "New York financial center", 40.706, -74.011, ['REMX','VanEck Rare Earth Strategic Metals ETF','rare-earths','critical-minerals','China','volatility'], ["earth.keylevels-rare-earth-remx", "earth.options-uranium-ura"], "#a3e635"),
    ("earth.options-solar-tan", "TAN Invesco Solar ETF Options Positioning", "TAN", "solar-etf", "New York financial center", 40.706, -74.011, ['TAN','Invesco Solar ETF','solar','renewable-energy','clean-energy','volatility'], ["earth.keylevels-solar-tan", "earth.options-utilities-xlu"], "#a3e635"),
    ("earth.options-homebuilders-xhb", "XHB SPDR S&P Homebuilders ETF Options Positioning", "XHB", "homebuilder-etf", "New York financial center", 40.706, -74.011, ['XHB','SPDR S&P Homebuilders ETF','homebuilders','housing','mortgage-rates','volatility'], ["earth.keylevels-homebuilders-xhb", "earth.options-realestate-xlre"], "#a3e635"),
    ("earth.options-home-construction-itb", "ITB iShares US Home Construction ETF Options Positioning", "ITB", "homebuilder-etf", "New York financial center", 40.706, -74.011, ['ITB','iShares US Home Construction ETF','homebuilders','housing','construction','volatility'], ["earth.keylevels-home-construction-itb", "earth.options-realestate-xlre"], "#a3e635"),
    ("earth.options-nasdaq-bull-tqqq", "TQQQ ProShares UltraPro QQQ ETF Options Positioning", "TQQQ", "leveraged-equity-etf", "New York financial center", 40.706, -74.011, ['TQQQ','ProShares UltraPro QQQ ETF','leveraged-ETF','Nasdaq','momentum','volatility'], ["earth.keylevels-nasdaq-bull-tqqq", "earth.options-nasdaq-qqq"], "#a3e635"),
    ("earth.options-nasdaq-bear-sqqq", "SQQQ ProShares UltraPro Short QQQ ETF Options Positioning", "SQQQ", "inverse-equity-etf", "New York financial center", 40.706, -74.011, ['SQQQ','ProShares UltraPro Short QQQ ETF','inverse-ETF','Nasdaq','hedging','volatility'], ["earth.keylevels-nasdaq-bear-sqqq", "earth.options-nasdaq-qqq"], "#a3e635"),
    ("earth.options-semiconductor-bull-soxl", "SOXL Direxion Daily Semiconductor Bull 3X ETF Options Positioning", "SOXL", "leveraged-semiconductor-etf", "New York financial center", 40.706, -74.011, ['SOXL','Direxion Daily Semiconductor Bull 3X ETF','leveraged-ETF','semiconductors','momentum','volatility'], ["earth.keylevels-semiconductor-bull-soxl", "earth.options-semiconductor-smh"], "#a3e635"),
    ("earth.options-semiconductor-bear-soxs", "SOXS Direxion Daily Semiconductor Bear 3X ETF Options Positioning", "SOXS", "inverse-semiconductor-etf", "New York financial center", 40.706, -74.011, ['SOXS','Direxion Daily Semiconductor Bear 3X ETF','inverse-ETF','semiconductors','hedging','volatility'], ["earth.keylevels-semiconductor-bear-soxs", "earth.options-semiconductor-smh"], "#a3e635"),
    ("earth.options-sp500-bull-spxl", "SPXL Direxion Daily S&P 500 Bull 3X ETF Options Positioning", "SPXL", "leveraged-equity-etf", "New York financial center", 40.706, -74.011, ['SPXL','Direxion Daily S&P 500 Bull 3X ETF','leveraged-ETF','S&P-500','momentum','volatility'], ["earth.keylevels-sp500-bull-spxl", "earth.options-sp500-spy"], "#a3e635"),
    ("earth.options-sp500-bear-spxs", "SPXS Direxion Daily S&P 500 Bear 3X ETF Options Positioning", "SPXS", "inverse-equity-etf", "New York financial center", 40.706, -74.011, ['SPXS','Direxion Daily S&P 500 Bear 3X ETF','inverse-ETF','S&P-500','hedging','volatility'], ["earth.keylevels-sp500-bear-spxs", "earth.options-sp500-spy"], "#a3e635"),
    ("earth.options-smallcap-bull-tna", "TNA Direxion Daily Small Cap Bull 3X ETF Options Positioning", "TNA", "leveraged-smallcap-etf", "New York financial center", 40.706, -74.011, ['TNA','Direxion Daily Small Cap Bull 3X ETF','leveraged-ETF','small-cap','momentum','volatility'], ["earth.keylevels-smallcap-bull-tna", "earth.options-russell-iwm"], "#a3e635"),
    ("earth.options-volatility-uvxy", "UVXY ProShares Ultra VIX Short-Term Futures ETF Options Positioning", "UVXY", "volatility-etf", "New York financial center", 40.706, -74.011, ['UVXY','ProShares Ultra VIX Short-Term Futures ETF','volatility','VIX-futures','hedging','volatility'], ["earth.keylevels-volatility-uvxy", "earth.options-vix"], "#a3e635"),
    ("earth.options-eli-lilly", "LLY Eli Lilly Options Positioning", "LLY", "single-stock", "Indianapolis pharmaceutical center", 39.768, -86.158, ['LLY','Eli Lilly','pharmaceuticals','GLP-1','healthcare','volatility'], ["earth.keylevels-eli-lilly", "earth.options-healthcare-xlv"], "#a3e635"),
    ("earth.options-walmart", "WMT Walmart Options Positioning", "WMT", "single-stock", "Bentonville retail center", 36.372, -94.208, ['WMT','Walmart','retail','consumer-staples','volatility'], ["earth.keylevels-walmart", "earth.options-staples-xlp"], "#a3e635"),
    ("earth.options-abbott", "ABT Abbott Laboratories Options Positioning", "ABT", "single-stock", "Abbott Park healthcare center", 42.302, -87.953, ['ABT','Abbott Laboratories','medical-devices','healthcare','volatility'], ["earth.keylevels-abbott", "earth.options-healthcare-xlv"], "#a3e635"),
    ("earth.options-att", "T AT&T Options Positioning", "T", "single-stock", "Dallas telecom center", 32.776, -96.797, ['T','AT&T','telecom','communications','volatility'], ["earth.keylevels-att", "earth.options-communication-xlc"], "#a3e635"),
    ("earth.options-verizon", "VZ Verizon Options Positioning", "VZ", "single-stock", "New York telecom center", 40.706, -74.011, ['VZ','Verizon','telecom','communications','volatility'], ["earth.keylevels-verizon", "earth.options-communication-xlc"], "#a3e635"),
    ("earth.options-comcast", "CMCSA Comcast Options Positioning", "CMCSA", "single-stock", "Philadelphia media center", 39.952, -75.165, ['CMCSA','Comcast','media','broadband','volatility'], ["earth.keylevels-comcast", "earth.options-communication-xlc"], "#a3e635"),
    ("earth.options-pfizer", "PFE Pfizer Options Positioning", "PFE", "single-stock", "New York pharmaceutical center", 40.706, -74.011, ['PFE','Pfizer','pharmaceuticals','healthcare','volatility'], ["earth.keylevels-pfizer", "earth.options-healthcare-xlv"], "#a3e635"),
    ("earth.options-nike", "NKE Nike Options Positioning", "NKE", "single-stock", "Beaverton consumer center", 45.487, -122.803, ['NKE','Nike','consumer','apparel','volatility'], ["earth.keylevels-nike", "earth.options-discretionary-xly"], "#a3e635"),
    ("earth.options-disney", "DIS Disney Options Positioning", "DIS", "single-stock", "Burbank media center", 34.180, -118.309, ['DIS','Disney','media','entertainment','volatility'], ["earth.keylevels-disney", "earth.options-communication-xlc"], "#a3e635"),
    ("earth.options-uber", "UBER Uber Options Positioning", "UBER", "single-stock", "San Francisco mobility center", 37.774, -122.419, ['UBER','Uber','mobility','logistics','volatility'], ["earth.keylevels-uber", "earth.options-industrials-xli"], "#a3e635"),
    ("earth.options-airbnb", "ABNB Airbnb Options Positioning", "ABNB", "single-stock", "San Francisco travel center", 37.774, -122.419, ['ABNB','Airbnb','travel','consumer','volatility'], ["earth.keylevels-airbnb", "earth.options-discretionary-xly"], "#a3e635"),
    ("earth.options-tsmc", "TSM TSMC Options Positioning", "TSM", "single-stock", "Hsinchu semiconductor center", 24.803, 120.965, ['TSM','TSMC','semiconductors','foundry','Taiwan','volatility'], ["earth.keylevels-tsmc", "earth.options-semiconductor-smh"], "#a3e635"),
    ("earth.options-alibaba", "BABA Alibaba Options Positioning", "BABA", "single-stock", "Hangzhou ecommerce center", 30.274, 120.155, ['BABA','Alibaba','ecommerce','China','cloud','volatility'], ["earth.keylevels-alibaba", "earth.options-china-fxi"], "#a3e635"),
    ("earth.options-asml", "ASML ASML Options Positioning", "ASML", "single-stock", "Veldhoven semiconductor-equipment center", 51.415, 5.409, ['ASML','ASML','semiconductors','lithography','equipment','volatility'], ["earth.keylevels-asml", "earth.options-semiconductor-smh"], "#a3e635"),
    ("earth.options-novo-nordisk", "NVO Novo Nordisk Options Positioning", "NVO", "single-stock", "Bagsvaerd pharmaceutical center", 55.762, 12.455, ['NVO','Novo Nordisk','pharmaceuticals','GLP-1','healthcare','volatility'], ["earth.keylevels-novo-nordisk", "earth.options-healthcare-xlv"], "#a3e635"),
    ("earth.options-toyota", "TM Toyota Options Positioning", "TM", "single-stock", "Toyota City automotive center", 35.082, 137.156, ['TM','Toyota','automobiles','manufacturing','volatility'], ["earth.keylevels-toyota", "earth.options-discretionary-xly"], "#a3e635"),
    ("earth.options-sap", "SAP SAP Options Positioning", "SAP", "single-stock", "Walldorf software center", 49.306, 8.642, ['SAP','SAP','software','enterprise-software','volatility'], ["earth.keylevels-sap", "earth.options-technology-xlk"], "#a3e635"),
    ("earth.options-arm-holdings", "ARM Arm Holdings Options Positioning", "ARM", "single-stock", "Cambridge semiconductor center", 52.205, 0.119, ['ARM','Arm Holdings','semiconductors','CPU','AI','volatility'], ["earth.keylevels-arm-holdings", "earth.options-semiconductor-smh"], "#a3e635"),
    ("earth.options-crowdstrike", "CRWD CrowdStrike Options Positioning", "CRWD", "single-stock", "Austin cybersecurity center", 30.267, -97.743, ['CRWD','CrowdStrike','cybersecurity','software','volatility'], ["earth.keylevels-crowdstrike", "earth.options-technology-xlk"], "#a3e635"),
    ("earth.options-palo-alto-networks", "PANW Palo Alto Networks Options Positioning", "PANW", "single-stock", "Santa Clara cybersecurity center", 37.354, -121.955, ['PANW','Palo Alto Networks','cybersecurity','software','volatility'], ["earth.keylevels-palo-alto-networks", "earth.options-technology-xlk"], "#a3e635"),
    ("earth.options-cloudflare", "NET Cloudflare Options Positioning", "NET", "single-stock", "San Francisco cloud-security center", 37.774, -122.419, ['NET','Cloudflare','cloud','cybersecurity','volatility'], ["earth.keylevels-cloudflare", "earth.options-technology-xlk"], "#a3e635"),
    ("earth.options-snowflake", "SNOW Snowflake Options Positioning", "SNOW", "single-stock", "Bozeman data-cloud center", 45.677, -111.042, ['SNOW','Snowflake','cloud','data-software','volatility'], ["earth.keylevels-snowflake", "earth.options-technology-xlk"], "#a3e635"),
    ("earth.options-datadog", "DDOG Datadog Options Positioning", "DDOG", "single-stock", "New York observability center", 40.706, -74.011, ['DDOG','Datadog','cloud','observability','volatility'], ["earth.keylevels-datadog", "earth.options-technology-xlk"], "#a3e635"),
    ("earth.options-zscaler", "ZS Zscaler Options Positioning", "ZS", "single-stock", "San Jose cybersecurity center", 37.338, -121.895, ['ZS','Zscaler','cybersecurity','cloud','volatility'], ["earth.keylevels-zscaler", "earth.options-technology-xlk"], "#a3e635"),
    ("earth.options-mongodb", "MDB MongoDB Options Positioning", "MDB", "single-stock", "New York software center", 40.706, -74.011, ['MDB','MongoDB','software','databases','volatility'], ["earth.keylevels-mongodb", "earth.options-technology-xlk"], "#a3e635"),
    ("earth.options-shopify", "SHOP Shopify Options Positioning", "SHOP", "single-stock", "Ottawa ecommerce center", 45.421, -75.697, ['SHOP','Shopify','ecommerce','software','volatility'], ["earth.keylevels-shopify", "earth.options-technology-xlk"], "#a3e635"),
    ("earth.options-ford", "F Ford Options Positioning", "F", "single-stock", "Dearborn automotive center", 42.322, -83.176, ['F','Ford','automobiles','manufacturing','volatility'], ["earth.keylevels-ford", "earth.options-discretionary-xly"], "#a3e635"),
    ("earth.options-general-motors", "GM General Motors Options Positioning", "GM", "single-stock", "Detroit automotive center", 42.331, -83.045, ['GM','General Motors','automobiles','manufacturing','volatility'], ["earth.keylevels-general-motors", "earth.options-discretionary-xly"], "#a3e635"),
    ("earth.options-paypal", "PYPL PayPal Options Positioning", "PYPL", "single-stock", "San Jose payments center", 37.338, -121.895, ['PYPL','PayPal','payments','fintech','volatility'], ["earth.keylevels-paypal", "earth.options-financial-xlf"], "#a3e635"),
    ("earth.options-blackstone", "BX Blackstone Options Positioning", "BX", "single-stock", "New York asset-management center", 40.706, -74.011, ['BX','Blackstone','asset-management','private-equity','volatility'], ["earth.keylevels-blackstone", "earth.options-financial-xlf"], "#a3e635"),
    ("earth.options-blackrock", "BLK BlackRock Options Positioning", "BLK", "single-stock", "New York asset-management center", 40.706, -74.011, ['BLK','BlackRock','asset-management','ETFs','volatility'], ["earth.keylevels-blackrock", "earth.options-financial-xlf"], "#a3e635"),
    ("earth.options-goldman-sachs", "GS Goldman Sachs Options Positioning", "GS", "single-stock", "New York banking center", 40.706, -74.011, ['GS','Goldman Sachs','banks','capital-markets','volatility'], ["earth.keylevels-goldman-sachs", "earth.options-financial-xlf"], "#a3e635"),
    ("earth.options-morgan-stanley", "MS Morgan Stanley Options Positioning", "MS", "single-stock", "New York banking center", 40.706, -74.011, ['MS','Morgan Stanley','banks','capital-markets','volatility'], ["earth.keylevels-morgan-stanley", "earth.options-financial-xlf"], "#a3e635"),
    ("earth.options-citigroup", "C Citigroup Options Positioning", "C", "single-stock", "New York banking center", 40.706, -74.011, ['C','Citigroup','banks','credit','volatility'], ["earth.keylevels-citigroup", "earth.options-financial-xlf"], "#a3e635"),
    ("earth.options-charles-schwab", "SCHW Charles Schwab Options Positioning", "SCHW", "single-stock", "Westlake brokerage center", 32.991, -97.193, ['SCHW','Charles Schwab','brokerage','asset-management','volatility'], ["earth.keylevels-charles-schwab", "earth.options-financial-xlf"], "#a3e635"),
    ("earth.options-progressive", "PGR Progressive Options Positioning", "PGR", "single-stock", "Mayfield Village insurance center", 41.548, -81.443, ['PGR','Progressive','insurance','financials','volatility'], ["earth.keylevels-progressive", "earth.options-financial-xlf"], "#a3e635"),
    ("earth.options-chubb", "CB Chubb Options Positioning", "CB", "single-stock", "Zurich insurance center", 47.376, 8.541, ['CB','Chubb','insurance','financials','volatility'], ["earth.keylevels-chubb", "earth.options-financial-xlf"], "#a3e635"),
    ("earth.options-travelers", "TRV Travelers Options Positioning", "TRV", "single-stock", "New York insurance center", 40.706, -74.011, ['TRV','Travelers','insurance','financials','volatility'], ["earth.keylevels-travelers", "earth.options-financial-xlf"], "#a3e635"),
    ("earth.options-american-express", "AXP American Express Options Positioning", "AXP", "single-stock", "New York payments center", 40.706, -74.011, ['AXP','American Express','payments','consumer-credit','volatility'], ["earth.keylevels-american-express", "earth.options-financial-xlf"], "#a3e635"),
    ("earth.options-sp-global", "SPGI S&P Global Options Positioning", "SPGI", "single-stock", "New York financial-data center", 40.706, -74.011, ['SPGI','S&P Global','financial-data','credit-ratings','volatility'], ["earth.keylevels-sp-global", "earth.options-financial-xlf"], "#a3e635"),

    ("earth.options-mara", "MARA MARA Holdings Options Positioning", "MARA", "single-stock", "Fort Lauderdale bitcoin-mining center", 26.122, -80.137, ["MARA", "MARA Holdings", "Bitcoin", "crypto-mining", "volatility"], ["earth.keylevels-mara", "earth.options-bitcoin-ibit"], "#a3e635"),
    ("earth.options-riot-platforms", "RIOT Riot Platforms Options Positioning", "RIOT", "single-stock", "Castle Rock bitcoin-mining center", 39.372, -104.856, ["RIOT", "Riot Platforms", "Bitcoin", "crypto-mining", "volatility"], ["earth.keylevels-riot-platforms", "earth.options-bitcoin-ibit"], "#a3e635"),
    ("earth.options-cleanspark", "CLSK CleanSpark Options Positioning", "CLSK", "single-stock", "Henderson bitcoin-mining center", 36.04, -115.037, ["CLSK", "CleanSpark", "Bitcoin", "crypto-mining", "volatility"], ["earth.keylevels-cleanspark", "earth.options-bitcoin-ibit"], "#a3e635"),
    ("earth.options-hut-8", "HUT Hut 8 Options Positioning", "HUT", "single-stock", "Miami bitcoin-mining center", 25.761, -80.191, ["HUT", "Hut 8", "Bitcoin", "crypto-mining", "volatility"], ["earth.keylevels-hut-8", "earth.options-bitcoin-ibit"], "#a3e635"),
    ("earth.options-terawulf", "WULF TeraWulf Options Positioning", "WULF", "single-stock", "Easton Maryland corporate center", 38.774, -76.076, ["WULF", "TeraWulf", "Bitcoin", "crypto-mining", "volatility"], ["earth.keylevels-terawulf", "earth.options-bitcoin-ibit"], "#a3e635"),
    ("earth.options-core-scientific", "CORZ Core Scientific Options Positioning", "CORZ", "single-stock", "Austin bitcoin-mining center", 30.267, -97.743, ["CORZ", "Core Scientific", "Bitcoin", "crypto-mining", "volatility"], ["earth.keylevels-core-scientific", "earth.options-bitcoin-ibit"], "#a3e635"),
    ("earth.options-sofi", "SOFI SoFi Technologies Options Positioning", "SOFI", "single-stock", "San Francisco fintech center", 37.774, -122.419, ["SOFI", "SoFi Technologies", "fintech", "consumer-credit", "volatility"], ["earth.keylevels-sofi", "earth.options-financial-xlf"], "#a3e635"),
    ("earth.options-roblox", "RBLX Roblox Options Positioning", "RBLX", "single-stock", "San Mateo gaming center", 37.562, -122.325, ["RBLX", "Roblox", "gaming", "consumer", "volatility"], ["earth.keylevels-roblox", "earth.options-discretionary-xly"], "#a3e635"),
    ("earth.options-draftkings", "DKNG DraftKings Options Positioning", "DKNG", "single-stock", "Boston sports-betting center", 42.36, -71.058, ["DKNG", "DraftKings", "sports-betting", "gaming", "volatility"], ["earth.keylevels-draftkings", "earth.options-discretionary-xly"], "#a3e635"),
    ("earth.options-gamestop", "GME GameStop Options Positioning", "GME", "single-stock", "Grapevine retail center", 32.934, -97.078, ["GME", "GameStop", "retail", "meme-stocks", "volatility"], ["earth.keylevels-gamestop", "earth.options-discretionary-xly"], "#a3e635"),
    ("earth.options-amc-entertainment", "AMC AMC Entertainment Options Positioning", "AMC", "single-stock", "Leawood cinema center", 38.922, -94.616, ["AMC", "AMC Entertainment", "entertainment", "meme-stocks", "volatility"], ["earth.keylevels-amc-entertainment", "earth.options-discretionary-xly"], "#a3e635"),
    ("earth.options-carvana", "CVNA Carvana Options Positioning", "CVNA", "single-stock", "Tempe ecommerce-auto center", 33.414, -111.943, ["CVNA", "Carvana", "used-cars", "consumer-credit", "volatility"], ["earth.keylevels-carvana", "earth.options-discretionary-xly"], "#a3e635"),
    ("earth.options-affirm", "AFRM Affirm Options Positioning", "AFRM", "single-stock", "San Francisco consumer-credit center", 37.774, -122.419, ["AFRM", "Affirm", "fintech", "consumer-credit", "volatility"], ["earth.keylevels-affirm", "earth.options-financial-xlf"], "#a3e635"),
    ("earth.options-upstart", "UPST Upstart Options Positioning", "UPST", "single-stock", "San Mateo consumer-credit center", 37.562, -122.325, ["UPST", "Upstart", "fintech", "consumer-credit", "volatility"], ["earth.keylevels-upstart", "earth.options-financial-xlf"], "#a3e635"),
    ("earth.options-c3ai", "AI C3.ai Options Positioning", "AI", "single-stock", "Redwood City enterprise-AI center", 37.485, -122.236, ["AI", "C3.ai", "artificial-intelligence", "software", "volatility"], ["earth.keylevels-c3ai", "earth.options-technology-xlk"], "#a3e635"),
    ("earth.options-supermicro", "SMCI Super Micro Computer Options Positioning", "SMCI", "single-stock", "San Jose AI-server center", 37.338, -121.895, ["SMCI", "Super Micro Computer", "AI-servers", "semiconductors", "volatility"], ["earth.keylevels-supermicro", "earth.options-semiconductor-smh"], "#a3e635"),
    ("earth.options-dell", "DELL Dell Technologies Options Positioning", "DELL", "single-stock", "Round Rock computing center", 30.508, -97.678, ["DELL", "Dell Technologies", "AI-servers", "computing", "volatility"], ["earth.keylevels-dell", "earth.options-technology-xlk"], "#a3e635"),
    ("earth.options-arista-networks", "ANET Arista Networks Options Positioning", "ANET", "single-stock", "Santa Clara networking center", 37.354, -121.955, ["ANET", "Arista Networks", "networking", "AI-infrastructure", "volatility"], ["earth.keylevels-arista-networks", "earth.options-technology-xlk"], "#a3e635"),
    ("earth.options-marvell", "MRVL Marvell Technology Options Positioning", "MRVL", "single-stock", "Santa Clara semiconductor center", 37.354, -121.955, ["MRVL", "Marvell Technology", "semiconductors", "AI-infrastructure", "volatility"], ["earth.keylevels-marvell", "earth.options-semiconductor-smh"], "#a3e635"),
    ("earth.options-lam-research", "LRCX Lam Research Options Positioning", "LRCX", "single-stock", "Fremont semiconductor-equipment center", 37.548, -121.988, ["LRCX", "Lam Research", "semiconductor-equipment", "AI", "volatility"], ["earth.keylevels-lam-research", "earth.options-semiconductor-smh"], "#a3e635"),
    ("earth.options-kla", "KLAC KLA Corp Options Positioning", "KLAC", "single-stock", "Milpitas semiconductor-equipment center", 37.428, -121.907, ["KLAC", "KLA Corp", "semiconductor-equipment", "AI", "volatility"], ["earth.keylevels-kla", "earth.options-semiconductor-smh"], "#a3e635"),
    ("earth.options-applovin", "APP AppLovin Options Positioning", "APP", "single-stock", "Palo Alto advertising-technology center", 37.441, -122.143, ["APP", "AppLovin", "advertising", "software", "volatility"], ["earth.keylevels-applovin", "earth.options-technology-xlk"], "#a3e635"),
    ("earth.options-take-two", "TTWO Take-Two Interactive Options Positioning", "TTWO", "single-stock", "New York gaming center", 40.706, -74.011, ["TTWO", "Take-Two Interactive", "gaming", "entertainment", "volatility"], ["earth.keylevels-take-two", "earth.options-discretionary-xly"], "#a3e635"),
    ("earth.options-rivian", "RIVN Rivian Options Positioning", "RIVN", "single-stock", "Irvine electric-vehicle center", 33.684, -117.826, ["RIVN", "Rivian", "electric-vehicles", "automobiles", "volatility"], ["earth.keylevels-rivian", "earth.options-discretionary-xly"], "#a3e635"),
    ("earth.options-lucid", "LCID Lucid Group Options Positioning", "LCID", "single-stock", "Newark electric-vehicle center", 37.52, -122.03, ["LCID", "Lucid Group", "electric-vehicles", "automobiles", "volatility"], ["earth.keylevels-lucid", "earth.options-discretionary-xly"], "#a3e635"),
    ("earth.options-first-solar", "FSLR First Solar Options Positioning", "FSLR", "single-stock", "Tempe solar center", 33.414, -111.943, ["FSLR", "First Solar", "solar", "renewable-energy", "volatility"], ["earth.keylevels-first-solar", "earth.options-energy-xle"], "#a3e635"),
    ("earth.options-enphase", "ENPH Enphase Energy Options Positioning", "ENPH", "single-stock", "Fremont solar-electronics center", 37.548, -121.988, ["ENPH", "Enphase Energy", "solar", "renewable-energy", "volatility"], ["earth.keylevels-enphase", "earth.options-energy-xle"], "#a3e635"),
    ("earth.options-oklo", "OKLO Oklo Options Positioning", "OKLO", "single-stock", "Santa Clara nuclear-energy center", 37.354, -121.955, ["OKLO", "Oklo", "nuclear-energy", "power", "volatility"], ["earth.keylevels-oklo", "earth.options-energy-xle"], "#a3e635"),
    ("earth.options-nuscale", "SMR NuScale Power Options Positioning", "SMR", "single-stock", "Portland nuclear-energy center", 45.515, -122.678, ["SMR", "NuScale Power", "nuclear-energy", "power", "volatility"], ["earth.keylevels-nuscale", "earth.options-energy-xle"], "#a3e635"),
    ("earth.options-nano-nuclear", "NNE Nano Nuclear Energy Options Positioning", "NNE", "single-stock", "New York nuclear-energy center", 40.706, -74.011, ["NNE", "Nano Nuclear Energy", "nuclear-energy", "power", "volatility"], ["earth.keylevels-nano-nuclear", "earth.options-energy-xle"], "#a3e635"),
    ("earth.options-ionq", "IONQ IonQ Options Positioning", "IONQ", "single-stock", "College Park quantum-computing center", 38.98, -76.937, ["IONQ", "IonQ", "quantum-computing", "technology", "volatility"], ["earth.keylevels-ionq", "earth.options-technology-xlk"], "#a3e635"),
    ("earth.options-rigetti", "RGTI Rigetti Computing Options Positioning", "RGTI", "single-stock", "Berkeley quantum-computing center", 37.871, -122.272, ["RGTI", "Rigetti Computing", "quantum-computing", "technology", "volatility"], ["earth.keylevels-rigetti", "earth.options-technology-xlk"], "#a3e635"),
    ("earth.options-dwave-quantum", "QBTS D-Wave Quantum Options Positioning", "QBTS", "single-stock", "Burnaby quantum-computing center", 49.248, -122.98, ["QBTS", "D-Wave Quantum", "quantum-computing", "technology", "volatility"], ["earth.keylevels-dwave-quantum", "earth.options-technology-xlk"], "#a3e635"),
    ("earth.options-quantum-computing-inc", "QUBT Quantum Computing Inc Options Positioning", "QUBT", "single-stock", "Hoboken quantum-computing center", 40.743, -74.032, ["QUBT", "Quantum Computing Inc", "quantum-computing", "technology", "volatility"], ["earth.keylevels-quantum-computing-inc", "earth.options-technology-xlk"], "#a3e635"),
    ("earth.options-ast-spacemobile", "ASTS AST SpaceMobile Options Positioning", "ASTS", "single-stock", "Midland satellite-connectivity center", 31.997, -102.078, ["ASTS", "AST SpaceMobile", "satellites", "communications", "volatility"], ["earth.keylevels-ast-spacemobile", "earth.options-technology-xlk"], "#a3e635"),
    ("earth.options-rocket-lab", "RKLB Rocket Lab Options Positioning", "RKLB", "single-stock", "Long Beach space-launch center", 33.77, -118.193, ["RKLB", "Rocket Lab", "space", "launch-services", "volatility"], ["earth.keylevels-rocket-lab", "earth.options-technology-xlk"], "#a3e635"),
    ("earth.options-intuitive-machines", "LUNR Intuitive Machines Options Positioning", "LUNR", "single-stock", "Houston lunar-exploration center", 29.76, -95.363, ["LUNR", "Intuitive Machines", "space", "lunar-exploration", "volatility"], ["earth.keylevels-intuitive-machines", "earth.options-technology-xlk"], "#a3e635"),
    ("earth.options-plug-power", "PLUG Plug Power Options Positioning", "PLUG", "single-stock", "Latham hydrogen center", 42.73, -73.78, ["PLUG", "Plug Power", "hydrogen", "renewable-energy", "volatility"], ["earth.keylevels-plug-power", "earth.options-energy-xle"], "#a3e635"),
    ("earth.options-fuelcell", "FCEL FuelCell Energy Options Positioning", "FCEL", "single-stock", "Danbury fuel-cell center", 41.394, -73.454, ["FCEL", "FuelCell Energy", "hydrogen", "renewable-energy", "volatility"], ["earth.keylevels-fuelcell", "earth.options-energy-xle"], "#a3e635"),
]

def dol_weekly_claims_source():
    return contextualize(
        manifest(
            'earth.dol-weekly-ui-claims', 'DOL Weekly UI Claims',
            'US Department of Labor ETA-539 state-reported weekly unemployment-insurance initial claims, continued weeks claimed, covered employment, insured unemployment rate, state breadth, and labor-market MSA.',
            'economic', 'https://oui.doleta.gov/unemploy/csv/ar539.csv', 'dol-weekly-claims', 21600000,
            '#f59e0b', 1, homepage='https://oui.doleta.gov/unemploy/DataDownloads.asp',
        ),
        'Washington DC labor-policy center', 38.897, -77.036,
        'labor-market', 'macro-rates', ['jobless-claims', 'labor-market', 'unemployment', 'rates'],
        ['earth.nasdaq-economic-events-today', 'earth.keylevels-treasury-tlt'],
    )


NEWS_AND_TRADING_SOURCES.append(dol_weekly_claims_source())
NEWS_AND_TRADING_SOURCES.append(contextualize(
    manifest(
        'earth.eia-weekly-petroleum-status', 'EIA Weekly Petroleum Status',
        'Official EIA weekly US commercial crude, SPR, gasoline, distillate, production, imports, exports, refinery-input inventory and supply balance with MSA and energy correlations.',
        'economic', 'https://ir.eia.gov/wpsr/table1.csv', 'eia-weekly-petroleum', 1800000,
        '#f97316', 1, homepage='https://www.eia.gov/petroleum/supply/weekly/',
    ),
    'Cushing Oklahoma oil-storage hub', 35.985, -96.767,
    'energy', 'commodities', ['EIA', 'oil', 'inventory', 'energy', 'inflation'],
    ['earth.intraday-xle', 'earth.intraday-uso', 'earth.doe-energy-news'],
))
NEWS_AND_TRADING_SOURCES.append(contextualize(
    manifest(
        'earth.eia-weekly-gas-storage', 'EIA Weekly Gas Storage Summary',
        'Official EIA weekly Lower-48 working natural-gas storage, regional withdrawals/injections, year and five-year comparisons, MSA, and heating-demand correlations.',
        'economic', 'https://ir.eia.gov/ngs/wngsr.csv', 'eia-weekly-gas-storage', 1800000,
        '#38bdf8', 1, homepage='https://ir.eia.gov/ngs/ngs.html',
    ),
    'Henry Hub Louisiana natural-gas benchmark', 30.037, -92.891,
    'energy', 'commodities', ['EIA', 'natural-gas', 'inventory', 'energy', 'weather'],
    ['earth.intraday-ung', 'earth.doe-energy-news'],
))
def bls_series_source(id_, name, series, description, keywords, related_layers, color='#f59e0b'):
    source = manifest(
        id_, name, description,
        'economic', f'https://api.bls.gov/publicAPI/v1/timeseries/data/{series}',
        'bls-series', 43200000, color, 1,
        homepage='https://www.bls.gov/developers/api_signature_v1.htm',
    )
    return contextualize(
        source, 'Washington DC labor-statistics center', 38.897, -77.036,
        'labor-market', 'macro-rates', keywords, related_layers,
    )

NEWS_AND_TRADING_SOURCES.extend([
    bls_series_source('earth.bls-total-nonfarm-payrolls', 'BLS Total Nonfarm Payrolls', 'CES0000000001',
        'Official BLS total nonfarm payroll employment level and monthly payroll change in thousands, with preliminary flags, labor-market MSA, and rates correlations.',
        ['payrolls', 'labor-market', 'employment', 'rates'], ['earth.nasdaq-economic-events-today', 'earth.keylevels-treasury-tlt'], '#f59e0b'),
    bls_series_source('earth.bls-unemployment-rate', 'BLS Unemployment Rate', 'LNS14000000',
        'Official BLS U-3 unemployment rate with monthly changes, labor-market MSA, and rates correlations.',
        ['unemployment-rate', 'labor-market', 'rates'], ['earth.bls-total-nonfarm-payrolls', 'earth.keylevels-treasury-tlt'], '#f97316'),
    bls_series_source('earth.bls-average-hourly-earnings', 'BLS Average Hourly Earnings', 'CES0500000003',
        'Official BLS average hourly earnings for total private employment with monthly/yearly wage-inflation changes and rates correlations.',
        ['wages', 'average-hourly-earnings', 'inflation', 'labor-market'], ['earth.bls-total-nonfarm-payrolls', 'earth.keylevels-treasury-tlt'], '#ef4444'),
    bls_series_source('earth.bls-labor-force-participation', 'BLS Labor Force Participation', 'LNS11300000',
        'Official BLS labor-force participation rate with monthly changes, labor-supply context, and rates correlations.',
        ['labor-force-participation', 'labor-supply', 'labor-market'], ['earth.bls-unemployment-rate', 'earth.keylevels-treasury-tlt'], '#84cc16'),
    bls_series_source('earth.bls-cpi-all-items', 'BLS CPI All Items', 'CUSR0000SA0',
        'Official BLS seasonally adjusted CPI all-items index with monthly/yearly inflation changes, macro MSA, and rates correlations.',
        ['CPI', 'inflation', 'consumer-prices', 'rates'], ['earth.keylevels-treasury-tlt', 'earth.nasdaq-economic-events-today'], '#dc2626'),
    bls_series_source('earth.bls-core-cpi', 'BLS Core CPI', 'CUSR0000SA0L1E',
        'Official BLS seasonally adjusted core CPI excluding food and energy with monthly/yearly inflation changes and rates correlations.',
        ['core-CPI', 'inflation', 'consumer-prices', 'rates'], ['earth.bls-cpi-all-items', 'earth.keylevels-treasury-tlt'], '#b91c1c'),
    bls_series_source('earth.bls-ppi-final-demand', 'BLS PPI Final Demand', 'WPSFD49207',
        'Official BLS seasonally adjusted producer-price index for final demand with monthly/yearly pipeline-inflation changes and rates correlations.',
        ['PPI', 'producer-prices', 'inflation', 'rates'], ['earth.bls-cpi-all-items', 'earth.keylevels-treasury-tlt'], '#f97316'),
    bls_series_source('earth.bls-jolts-job-openings', 'BLS JOLTS Job Openings', 'JTS000000000000000JOL',
        'Official BLS JOLTS total nonfarm job openings in thousands with monthly labor-demand changes and rates correlations.',
        ['JOLTS', 'job-openings', 'labor-demand', 'labor-market'], ['earth.bls-total-nonfarm-payrolls', 'earth.keylevels-treasury-tlt'], '#eab308'),
])

NEWS_AND_TRADING_SOURCES.extend(YAHOO_NEWS_SOURCES)
NEWS_AND_TRADING_SOURCES.extend(
    chart_levels_source(*spec) for spec in CHART_LEVEL_SPECS
)
NEWS_AND_TRADING_SOURCES.extend(
    options_source(*spec) for spec in OPTIONS_SPECS
)
for source in NEWS_AND_TRADING_SOURCES:
    if source["id"] == "earth.gdelt-global-news-events":
        source["x-wwv-source"].update({
            "theme": "global-geolocated-news",
            "assetClass": "macro-political-risk",
            "eventGeography": "native-action-actor-coordinates",
            "correlationKeywords": ["news", "conflict", "diplomacy", "protests", "sanctions", "supply-chain-risk"],
            "relatedLayers": ["earth.google-news-geopolitical-risk", "earth.google-news-shipping-supply-chain", "earth.google-news-energy-commodities"],
        })
        source["mcpCapabilities"].extend(["news", "trading-correlation", "geolocated-events"])


def nyfed_source(id_, name, description, url, fmt, max_entities, poll_ms, keywords, related_layers, color="#38bdf8"):
    return contextualize(
        manifest(
            id_, name, description, "economic", url, fmt, poll_ms, color, max_entities,
            headers={"user-agent": "WorldWideView-Rust/0.1", "accept": "application/json"},
            homepage="https://markets.newyorkfed.org/static/docs/markets-api.html",
            license_name="Federal Reserve Bank of New York public markets data",
        ),
        "Federal Reserve Bank of New York", 40.708, -74.008, "money-markets", "rates",
        keywords, related_layers,
    )


def treasury_yield_source():
    url = (
        "https://home.treasury.gov/resource-center/data-chart-center/interest-rates/"
        "daily-treasury-rates.csv/{year}/all?type=daily_treasury_yield_curve"
        "&field_tdr_date_value={year}&page&_format=csv"
    )
    return contextualize(
        manifest(
            "earth.treasury-yield-curve", "US Treasury Yield Curve",
            "Official US Treasury daily yield-curve rates with 2Y/10Y/30Y benchmarks, curve spreads, inversion/flat/normal shape, key levels, and MSA-style macro market-structure metadata.",
            "economic", url, "treasury-yield-curve", 21600000, "#facc15", 1,
            homepage="https://home.treasury.gov/resource-center/data-chart-center/interest-rates",
            license_name="US government public data",
        ),
        "US Treasury Washington DC", 38.895, -77.036, "treasuries", "rates",
        ["Treasuries", "interest-rates", "yield-curve", "inflation"],
        ["earth.keylevels-us-10y", "earth.google-news-central-banks-rates", "earth.ecb-euro-fx-reference"],
    )




def treasury_auctions_source(id_, name, security_label, filter_query, keywords, related_layers,
                             color="#fde047"):
    query = urllib.parse.urlencode({
        "sort": "-auction_date",
        "page[size]": "40",
        "filter": filter_query,
    })
    url = "https://api.fiscaldata.treasury.gov/services/api/fiscal_service/v1/accounting/od/auctions_query?" + query
    return contextualize(
        manifest(
            id_, name,
            f"Official US Treasury FiscalData {security_label} auction calendar/results: CUSIP, auction maturity, competitive closing time, high yield/rate, bid-to-cover demand, accepted/tendered amounts, indirect/direct/primary-dealer takedown, auction key levels, and MSA-style demand metadata.",
            "economic", url, "treasury-auctions", 21600000, color, 40,
            homepage="https://fiscaldata.treasury.gov/datasets/treasury-securities-auctions/auctions-query",
            license_name="US government public data",
        ),
        "US Treasury Washington DC", 38.895, -77.036, "treasury-auctions", "rates",
        keywords, related_layers,
    )


CFTC_SPECS = [
    ("earth.cftc-wheat-positioning", "CFTC Wheat Futures Positioning", "cftc-cot-disaggregated", ["WHEAT-SRW", "WHEAT-HRW"], "agricultural-commodity", "Chicago Board of Trade", 41.878, -87.632, ["wheat", "grain", "positioning"], ["earth.keylevels-wheat", "earth.yahoo-news-wheat"]),
    ("earth.cftc-corn-positioning", "CFTC Corn Futures Positioning", "cftc-cot-disaggregated", ["CORN -"], "agricultural-commodity", "Chicago Board of Trade", 41.878, -87.632, ["corn", "grain", "positioning"], ["earth.keylevels-corn"]),
    ("earth.cftc-soybeans-positioning", "CFTC Soybean Futures Positioning", "cftc-cot-disaggregated", ["SOYBEANS -"], "agricultural-commodity", "Chicago Board of Trade", 41.878, -87.632, ["soybeans", "oilseeds", "positioning"], ["earth.keylevels-soybeans"]),
    ("earth.cftc-gold-positioning", "CFTC Gold Futures Positioning", "cftc-cot-disaggregated", ["GOLD - COMMODITY"], "metals-commodity", "New York Mercantile Exchange", 40.706, -74.011, ["gold", "metals", "positioning"], ["earth.keylevels-gold", "earth.options-gold-gld"]),
    ("earth.cftc-silver-positioning", "CFTC Silver Futures Positioning", "cftc-cot-disaggregated", ["SILVER - COMMODITY"], "metals-commodity", "New York Mercantile Exchange", 40.706, -74.011, ["silver", "metals", "positioning"], ["earth.keylevels-silver", "earth.options-silver-slv"]),
    ("earth.cftc-copper-positioning", "CFTC Copper Futures Positioning", "cftc-cot-disaggregated", ["COPPER-"], "metals-commodity", "New York Mercantile Exchange", 40.706, -74.011, ["copper", "metals", "positioning"], ["earth.keylevels-copper", "earth.usgs-mrds-mineral-sites"]),
    ("earth.cftc-sp500-positioning", "CFTC S&P 500 Futures Positioning", "cftc-cot-financial", ["E-MINI S&P 500 -", "MICRO E-MINI S&P 500"], "equity-index", "Chicago Mercantile Exchange", 41.878, -87.632, ["stocks", "risk-sentiment", "positioning"], ["earth.keylevels-sp500", "earth.options-sp500-spy"]),
    ("earth.cftc-euro-positioning", "CFTC Euro FX Futures Positioning", "cftc-cot-financial", ["EURO FX -"], "fx", "Chicago Mercantile Exchange", 41.878, -87.632, ["euro", "dollar", "positioning"], ["earth.keylevels-euro-usd"]),
    ("earth.cftc-yen-positioning", "CFTC Japanese Yen Futures Positioning", "cftc-cot-financial", ["JAPANESE YEN -"], "fx", "Chicago Mercantile Exchange", 41.878, -87.632, ["yen", "dollar", "positioning"], ["earth.keylevels-dollar-yen"]),
    ("earth.cftc-bitcoin-positioning", "CFTC Bitcoin Futures Positioning", "cftc-cot-financial", ["BITCOIN - CHICAGO"], "crypto", "Chicago Mercantile Exchange", 41.878, -87.632, ["Bitcoin", "crypto", "positioning"], ["earth.keylevels-bitcoin", "earth.yahoo-news-bitcoin"]),
    ("earth.cftc-treasury-2y-positioning", "CFTC 2-Year Treasury Futures Positioning", "cftc-cot-financial", ['UST 2Y NOTE -', '2-YEAR U.S. TREASURY NOTES -'], "rates", "Chicago Mercantile Exchange", 41.878, -87.632, ['Treasuries', 'front-end-rates', 'positioning'], ['earth.treasury-yield-curve', 'earth.fred-dgs2', 'earth.options-treasury-tlt']),
    ("earth.cftc-treasury-5y-positioning", "CFTC 5-Year Treasury Futures Positioning", "cftc-cot-financial", ['UST 5Y NOTE -', '5-YEAR U.S. TREASURY NOTES -'], "rates", "Chicago Mercantile Exchange", 41.878, -87.632, ['Treasuries', 'belly-rates', 'positioning'], ['earth.treasury-yield-curve', 'earth.fred-dgs10', 'earth.options-treasury-tlt']),
    ("earth.cftc-treasury-10y-positioning", "CFTC 10-Year Treasury Futures Positioning", "cftc-cot-financial", ['UST 10Y NOTE -', 'ULTRA UST 10Y -', '10-YEAR U.S. TREASURY NOTES -'], "rates", "Chicago Mercantile Exchange", 41.878, -87.632, ['Treasuries', 'interest-rates', 'positioning'], ['earth.treasury-yield-curve', 'earth.fred-dgs10', 'earth.keylevels-us-10y']),
    ("earth.cftc-treasury-bond-positioning", "CFTC Treasury Bond Futures Positioning", "cftc-cot-financial", ['UST BOND -', 'ULTRA UST BOND -', 'U.S. TREASURY BONDS -', 'LONG-TERM U.S. TREASURY BONDS -'], "rates", "Chicago Mercantile Exchange", 41.878, -87.632, ['Treasuries', 'long-end-rates', 'positioning'], ['earth.treasury-yield-curve', 'earth.fred-dgs30', 'earth.options-treasury-tlt']),
    ("earth.cftc-fedfunds-positioning", "CFTC Fed Funds Futures Positioning", "cftc-cot-financial", ['30-DAY FEDERAL FUNDS -', 'FED FUNDS -'], "rates", "Chicago Mercantile Exchange", 41.878, -87.632, ['Federal-Reserve', 'policy-rates', 'positioning'], ['earth.federal-reserve-press', 'earth.fred-fedfunds', 'earth.treasury-yield-curve']),
    ("earth.cftc-sofr-positioning", "CFTC SOFR Futures Positioning", "cftc-cot-financial", ['SOFR-3M -', 'SOFR-1M -', '3-MONTH SOFR -', '1-MONTH SOFR -'], "rates", "Chicago Mercantile Exchange", 41.878, -87.632, ['SOFR', 'money-markets', 'positioning'], ['earth.fred-sofr', 'earth.cftc-fedfunds-positioning']),
    ("earth.cftc-nasdaq-positioning", "CFTC Nasdaq 100 Futures Positioning", "cftc-cot-financial", ['NASDAQ MINI -', 'NASDAQ-100 Consolidated', 'MICRO E-MINI NASDAQ-100', 'NASDAQ-100 STOCK INDEX'], "equity-index", "Chicago Mercantile Exchange", 41.878, -87.632, ['Nasdaq', 'technology', 'risk-sentiment', 'positioning'], ['earth.keylevels-nasdaq', 'earth.options-nasdaq-qqq']),
    ("earth.cftc-russell2000-positioning", "CFTC Russell 2000 Futures Positioning", "cftc-cot-financial", ['RUSSELL E-MINI -', 'MICRO E-MINI RUSSELL 2000', 'E-MINI RUSSELL 2000 INDEX'], "equity-index", "Chicago Mercantile Exchange", 41.878, -87.632, ['small-caps', 'risk-sentiment', 'positioning'], ['earth.options-russell-iwm', 'earth.keylevels-sp500']),
    ("earth.cftc-dow-positioning", "CFTC Dow Futures Positioning", "cftc-cot-financial", ['DJIA Consolidated', 'DJIA x $5', 'MICRO E-MINI DJIA', 'DOW JONES INDUSTRIAL AVERAGE -'], "equity-index", "Chicago Mercantile Exchange", 41.878, -87.632, ['Dow-Jones', 'stocks', 'positioning'], ['earth.options-dow-dia', 'earth.keylevels-sp500']),
    ("earth.cftc-eafe-positioning", "CFTC EAFE Futures Positioning", "cftc-cot-financial", ['MSCI EAFE', 'E-MINI MSCI EAFE -'], "equity-index", "ICE Futures US New York", 40.706, -74.011, ['developed-markets', 'international-stocks', 'positioning'], ['earth.options-developed-efa', 'earth.google-news-europe-markets']),
    ("earth.cftc-emergingmarkets-positioning", "CFTC Emerging Markets Futures Positioning", "cftc-cot-financial", ['MSCI EM INDEX -', 'MSCI EMERGING MKTS INDEX -', 'E-MINI MSCI EMERGING MARKETS -'], "equity-index", "ICE Futures US New York", 40.706, -74.011, ['emerging-markets', 'international-stocks', 'positioning'], ['earth.options-emerging-eem', 'earth.google-news-asia-pacific-markets']),
    ("earth.cftc-sp-energy-positioning", "CFTC S&P Energy Futures Positioning", "cftc-cot-financial", ['E-MINI S&P ENERGY INDEX -'], "energy-equity", "Chicago Mercantile Exchange", 41.878, -87.632, ['energy-stocks', 'oil', 'positioning'], ['earth.options-energy-xle', 'earth.keylevels-wti-crude']),
    ("earth.cftc-sp-financial-positioning", "CFTC S&P Financial Futures Positioning", "cftc-cot-financial", ['E-MINI S&P FINANCIAL INDEX -'], "financial-equity", "Chicago Mercantile Exchange", 41.878, -87.632, ['banks', 'credit', 'positioning'], ['earth.options-financial-xlf', 'earth.options-jpmorgan']),
    ("earth.cftc-sp-technology-positioning", "CFTC S&P Technology Futures Positioning", "cftc-cot-financial", ['E-MINI S&P TECHNOLOGY INDEX -'], "technology-equity", "Chicago Mercantile Exchange", 41.878, -87.632, ['technology', 'AI', 'positioning'], ['earth.options-technology-xlk', 'earth.cftc-nasdaq-positioning']),
    ("earth.cftc-sp-utilities-positioning", "CFTC S&P Utilities Futures Positioning", "cftc-cot-financial", ['E-MINI S&P UTILITIES INDEX -'], "utilities-equity", "Chicago Mercantile Exchange", 41.878, -87.632, ['utilities', 'power', 'rates', 'positioning'], ['earth.options-utilities-xlu', 'earth.wri-power-plants']),
    ("earth.cftc-sp-healthcare-positioning", "CFTC S&P Healthcare Futures Positioning", "cftc-cot-financial", ['E-MINI S&P HEALTH CARE INDEX -'], "healthcare-equity", "Chicago Mercantile Exchange", 41.878, -87.632, ['healthcare', 'pharmaceuticals', 'positioning'], ['earth.options-healthcare-xlv']),
    ("earth.cftc-sp-realestate-positioning", "CFTC Real Estate Futures Positioning", "cftc-cot-financial", ['E-MINI S&P REAL ESTATE INDEX -', 'DOW JONES U.S. REAL ESTATE IDX -'], "real-estate-equity", "Chicago Mercantile Exchange", 41.878, -87.632, ['real-estate', 'rates', 'positioning'], ['earth.fred-houst', 'earth.options-treasury-tlt']),
    ("earth.cftc-bloomberg-commodity-positioning", "CFTC Bloomberg Commodity Index Positioning", "cftc-cot-financial", ['BBG COMMODITY -', 'BLOOMBERG COMMODITY INDEX -'], "commodity-index", "Chicago Mercantile Exchange", 41.878, -87.632, ['commodities', 'inflation', 'positioning'], ['earth.cftc-gold-positioning', 'earth.cftc-wheat-positioning', 'earth.google-news-energy-commodities']),
    ("earth.cftc-pound-positioning", "CFTC British Pound Futures Positioning", "cftc-cot-financial", ['BRITISH POUND -'], "fx", "Chicago Mercantile Exchange", 41.878, -87.632, ['sterling', 'dollar', 'positioning'], ['earth.bank-of-england-news', 'earth.keylevels-euro-usd']),
    ("earth.cftc-australian-dollar-positioning", "CFTC Australian Dollar Futures Positioning", "cftc-cot-financial", ['AUSTRALIAN DOLLAR -'], "fx", "Chicago Mercantile Exchange", 41.878, -87.632, ['Australian-dollar', 'commodity-currencies', 'positioning'], ['earth.google-news-asia-pacific-markets', 'earth.fred-dtwexbgs']),
    ("earth.cftc-canadian-dollar-positioning", "CFTC Canadian Dollar Futures Positioning", "cftc-cot-financial", ['CANADIAN DOLLAR -'], "fx", "Chicago Mercantile Exchange", 41.878, -87.632, ['Canadian-dollar', 'oil', 'positioning'], ['earth.keylevels-wti-crude', 'earth.fred-dtwexbgs']),
    ("earth.cftc-mexican-peso-positioning", "CFTC Mexican Peso Futures Positioning", "cftc-cot-financial", ['MEXICAN PESO -'], "fx", "Chicago Mercantile Exchange", 41.878, -87.632, ['Mexican-peso', 'emerging-markets', 'positioning'], ['earth.fred-dexmxus', 'earth.options-emerging-eem']),
    ("earth.cftc-brazilian-real-positioning", "CFTC Brazilian Real Futures Positioning", "cftc-cot-financial", ['BRAZILIAN REAL -'], "fx", "Chicago Mercantile Exchange", 41.878, -87.632, ['Brazilian-real', 'commodities', 'positioning'], ['earth.options-brazil-ewz', 'earth.g1-brazil-economy-news']),
    ("earth.cftc-dollar-index-positioning", "CFTC US Dollar Index Futures Positioning", "cftc-cot-financial", ['USD INDEX -'], "fx", "ICE Futures US New York", 40.706, -74.011, ['dollar-index', 'reserve-currency', 'positioning'], ['earth.fred-dtwexbgs', 'earth.ecb-euro-fx-reference']),
    ("earth.cftc-swiss-franc-positioning", "CFTC Swiss Franc Futures Positioning", "cftc-cot-financial", ['SWISS FRANC -'], "fx", "Chicago Mercantile Exchange", 41.878, -87.632, ['Swiss-franc', 'safe-haven', 'positioning'], ['earth.keylevels-euro-usd', 'earth.ecb-euro-fx-reference']),
    ("earth.cftc-vix-positioning", "CFTC VIX Futures Positioning", "cftc-cot-financial", ['VIX FUTURES -'], "volatility-index", "Chicago Mercantile Exchange", 41.878, -87.632, ['VIX', 'volatility', 'positioning'], ['earth.options-vix', 'earth.keylevels-vix']),
    ("earth.cftc-investmentgrade-credit-positioning", "CFTC Investment-Grade Credit Futures Positioning", "cftc-cot-financial", ['BLOOMBERG IG CREDIT FUTURES -'], "credit", "Chicago Mercantile Exchange", 41.878, -87.632, ['investment-grade', 'credit', 'positioning'], ['earth.options-corporate-lqd', 'earth.fred-bamlc0a0cm']),
    ("earth.cftc-ethereum-positioning", "CFTC Ethereum Futures Positioning", "cftc-cot-financial", ['ETHER CASH SETTLED -', 'MICRO ETHER  -'], "crypto", "Chicago Mercantile Exchange", 41.878, -87.632, ['Ethereum', 'crypto', 'positioning'], ['earth.deribit-ethereum-options', 'earth.coinbase-ethereum-orderbook']),
    ("earth.cftc-solana-positioning", "CFTC Solana Futures Positioning", "cftc-cot-financial", ['SOL - CHICAGO MERCANTILE EXCHANGE', 'NANO SOLANA'], "crypto", "Chicago Mercantile Exchange", 41.878, -87.632, ['Solana', 'crypto', 'positioning'], ['earth.coinbase-solana-orderbook', 'earth.deribit-bitcoin-options']),
    ("earth.cftc-xrp-positioning", "CFTC XRP Futures Positioning", "cftc-cot-financial", ['MICRO XRP -', 'XRP - CHICAGO MERCANTILE EXCHANGE'], "crypto", "Chicago Mercantile Exchange", 41.878, -87.632, ['XRP', 'crypto', 'positioning'], ['earth.coinbase-bitcoin-orderbook', 'earth.cftc-bitcoin-positioning']),
    ("earth.cftc-wti-crude-positioning", "CFTC WTI Crude Futures Positioning", "cftc-cot-disaggregated", ['WTI-PHYSICAL -', 'WTI FINANCIAL CRUDE OIL -', 'WTI CRUDE OIL 1ST LINE -'], "energy-commodity", "New York Mercantile Exchange", 40.706, -74.011, ['crude-oil', 'WTI', 'energy', 'positioning'], ['earth.keylevels-wti-crude', 'earth.options-crude-uso', 'earth.google-news-energy-commodities']),
    ("earth.cftc-naturalgas-positioning", "CFTC Natural Gas Futures Positioning", "cftc-cot-disaggregated", ['HENRY HUB -', 'HENRY HUB LAST DAY FIN -', 'HENRY HUB PENULTIMATE NAT GAS -'], "energy-commodity", "New York Mercantile Exchange", 40.706, -74.011, ['natural-gas', 'Henry-Hub', 'energy', 'positioning'], ['earth.keylevels-natural-gas', 'earth.options-natural-gas-ung', 'earth.google-news-energy-commodities']),
    ("earth.cftc-gasoline-positioning", "CFTC RBOB Gasoline Futures Positioning", "cftc-cot-disaggregated", ['GASOLINE RBOB -'], "energy-commodity", "New York Mercantile Exchange", 40.706, -74.011, ['gasoline', 'refined-products', 'energy', 'positioning'], ['earth.keylevels-wti-crude', 'earth.options-energy-xle']),
    ("earth.cftc-diesel-positioning", "CFTC NY Harbor Diesel Futures Positioning", "cftc-cot-disaggregated", ['NY HARBOR ULSD -', '#2 HEATING OIL, NY HARBOR-ULSD -'], "energy-commodity", "New York Mercantile Exchange", 40.706, -74.011, ['diesel', 'heating-oil', 'refined-products', 'positioning'], ['earth.keylevels-wti-crude', 'earth.options-energy-xle']),
    ("earth.cftc-soybean-meal-positioning", "CFTC Soybean Meal Futures Positioning", "cftc-cot-disaggregated", ['SOYBEAN MEAL -'], "agricultural-commodity", "Chicago Board of Trade", 41.878, -87.632, ['soybean-meal', 'oilseeds', 'feed', 'positioning'], ['earth.cftc-soybeans-positioning', 'earth.keylevels-soybeans']),
    ("earth.cftc-soybean-oil-positioning", "CFTC Soybean Oil Futures Positioning", "cftc-cot-disaggregated", ['SOYBEAN OIL -'], "agricultural-commodity", "Chicago Board of Trade", 41.878, -87.632, ['soybean-oil', 'oilseeds', 'biofuel', 'positioning'], ['earth.cftc-soybeans-positioning', 'earth.keylevels-soybeans']),
    ("earth.cftc-rough-rice-positioning", "CFTC Rough Rice Futures Positioning", "cftc-cot-disaggregated", ['ROUGH RICE -'], "agricultural-commodity", "Chicago Board of Trade", 41.878, -87.632, ['rice', 'grains', 'food', 'positioning'], ['earth.cftc-wheat-positioning']),
    ("earth.cftc-cocoa-positioning", "CFTC Cocoa Futures Positioning", "cftc-cot-disaggregated", ['COCOA - ICE FUTURES U.S.'], "agricultural-commodity", "ICE Futures US New York", 40.706, -74.011, ['cocoa', 'soft-commodities', 'food', 'positioning'], ['earth.cftc-bloomberg-commodity-positioning']),
    ("earth.cftc-coffee-positioning", "CFTC Coffee Futures Positioning", "cftc-cot-disaggregated", ['COFFEE C -'], "agricultural-commodity", "ICE Futures US New York", 40.706, -74.011, ['coffee', 'soft-commodities', 'food', 'positioning'], ['earth.cftc-bloomberg-commodity-positioning']),
    ("earth.cftc-sugar-positioning", "CFTC Sugar Futures Positioning", "cftc-cot-disaggregated", ['SUGAR NO. 11 -'], "agricultural-commodity", "ICE Futures US New York", 40.706, -74.011, ['sugar', 'soft-commodities', 'food', 'positioning'], ['earth.cftc-bloomberg-commodity-positioning']),
    ("earth.cftc-cotton-positioning", "CFTC Cotton Futures Positioning", "cftc-cot-disaggregated", ['COTTON NO. 2 -'], "agricultural-commodity", "ICE Futures US New York", 40.706, -74.011, ['cotton', 'soft-commodities', 'textiles', 'positioning'], ['earth.cftc-bloomberg-commodity-positioning']),
    ("earth.cftc-canola-positioning", "CFTC Canola Futures Positioning", "cftc-cot-disaggregated", ['CANOLA - ICE FUTURES U.S.'], "agricultural-commodity", "ICE Futures US New York", 40.706, -74.011, ['canola', 'oilseeds', 'food', 'positioning'], ['earth.cftc-soybeans-positioning']),
    ("earth.cftc-live-cattle-positioning", "CFTC Live Cattle Futures Positioning", "cftc-cot-disaggregated", ['LIVE CATTLE -'], "agricultural-commodity", "Chicago Mercantile Exchange", 41.878, -87.632, ['live-cattle', 'livestock', 'food', 'positioning'], ['earth.cftc-corn-positioning']),
    ("earth.cftc-feeder-cattle-positioning", "CFTC Feeder Cattle Futures Positioning", "cftc-cot-disaggregated", ['FEEDER CATTLE -'], "agricultural-commodity", "Chicago Mercantile Exchange", 41.878, -87.632, ['feeder-cattle', 'livestock', 'food', 'positioning'], ['earth.cftc-live-cattle-positioning', 'earth.cftc-corn-positioning']),
    ("earth.cftc-lean-hogs-positioning", "CFTC Lean Hogs Futures Positioning", "cftc-cot-disaggregated", ['LEAN HOGS -'], "agricultural-commodity", "Chicago Mercantile Exchange", 41.878, -87.632, ['lean-hogs', 'livestock', 'food', 'positioning'], ['earth.cftc-corn-positioning']),
    ("earth.cftc-lumber-positioning", "CFTC Lumber Futures Positioning", "cftc-cot-disaggregated", ['LUMBER -'], "industrial-commodity", "Chicago Mercantile Exchange", 41.878, -87.632, ['lumber', 'housing', 'construction', 'positioning'], ['earth.fred-houst', 'earth.fred-permit']),
    ("earth.cftc-platinum-positioning", "CFTC Platinum Futures Positioning", "cftc-cot-disaggregated", ['PLATINUM -'], "metals-commodity", "New York Mercantile Exchange", 40.706, -74.011, ['platinum', 'precious-metals', 'automotive', 'positioning'], ['earth.cftc-gold-positioning', 'earth.usgs-mrds-mineral-sites']),
    ("earth.cftc-palladium-positioning", "CFTC Palladium Futures Positioning", "cftc-cot-disaggregated", ['PALLADIUM -'], "metals-commodity", "New York Mercantile Exchange", 40.706, -74.011, ['palladium', 'precious-metals', 'automotive', 'positioning'], ['earth.cftc-gold-positioning', 'earth.usgs-mrds-mineral-sites']),
    ("earth.cftc-aluminum-positioning", "CFTC Aluminum Futures Positioning", "cftc-cot-disaggregated", ['ALUMINUM MWP -', 'ALUMINUM - COMMODITY EXCHANGE INC.'], "metals-commodity", "New York Mercantile Exchange", 40.706, -74.011, ['aluminum', 'industrial-metals', 'manufacturing', 'positioning'], ['earth.cftc-copper-positioning', 'earth.usgs-mrds-mineral-sites']),
    ("earth.cftc-milk-positioning", "CFTC Class III Milk Futures Positioning", "cftc-cot-disaggregated", ['MILK, Class III -'], "agricultural-commodity", "Chicago Mercantile Exchange", 41.878, -87.632, ['milk', 'dairy', 'food', 'positioning'], ['earth.cftc-live-cattle-positioning']),
]

EXTRA_RSS_SOURCES = [
    rss_news_source("earth.cnbc-markets-news", "CNBC Markets Headlines", "CNBC market, macro, commodity, earnings, and trading headlines geocoded when explicit places are mentioned.", "https://www.cnbc.com/id/100003114/device/rss/rss.html", "economic", "New York financial center", 40.706, -74.011, "markets", "multi-asset", ["markets", "earnings", "macro"], ["earth.google-news-world-markets", "earth.keylevels-sp500"]),
    rss_news_source("earth.cnbc-economy-news", "CNBC Economy News", "CNBC economy coverage of inflation, labor, growth, central banks, fiscal policy, and consumer conditions for US macro and rates correlation.", "https://search.cnbc.com/rs/search/combinedcms/view.xml?partnerId=wrss01&id=10001147", "economic", "New York financial center", 40.706, -74.011, "macro-news", "multi-asset", ["economy", "inflation", "labor", "central-banks", "United-States"], ["earth.federal-reserve-press", "earth.treasury-yield-curve", "earth.cnbc-markets-news"], color="#facc15"),
    rss_news_source("earth.cnbc-finance-news", "CNBC Finance News", "CNBC finance coverage of banking, insurers, asset managers, credit, fintech, and financial-market institutions for financial-sector correlation.", "https://search.cnbc.com/rs/search/combinedcms/view.xml?partnerId=wrss01&id=10000664", "economic", "New York financial center", 40.706, -74.011, "financial-sector-news", "financial-equities", ["finance", "banking", "credit", "asset-management", "fintech"], ["earth.options-financial-xlf", "earth.keylevels-sp500", "earth.cnbc-markets-news"], color="#facc15"),
    rss_news_source("earth.cnbc-investing-news", "CNBC Investing News", "CNBC investing coverage of equities, ETFs, bonds, commodities, portfolio strategy, and market-moving company news for cross-asset trading correlation.", "https://search.cnbc.com/rs/search/combinedcms/view.xml?partnerId=wrss01&id=15839135", "economic", "New York financial center", 40.706, -74.011, "markets-news", "multi-asset", ["investing", "equities", "ETFs", "bonds", "commodities"], ["earth.cnbc-markets-news", "earth.keylevels-sp500", "earth.options-sp500-spy"], color="#facc15"),
    rss_news_source("earth.marketwatch-topstories-news", "MarketWatch Top Stories", "MarketWatch market-moving top stories correlated with key levels, options positioning, central banks, and sector news.", "https://feeds.marketwatch.com/marketwatch/topstories/", "economic", "New York financial center", 40.706, -74.011, "markets", "multi-asset", ["markets", "stocks", "personal-finance"], ["earth.google-news-world-markets", "earth.options-sp500-spy"]),
    rss_news_source("earth.aljazeera-world-news", "Al Jazeera World News", "Al Jazeera world headlines with explicit-place geocoding for geopolitical, conflict, energy, and supply-chain risk correlation.", "https://www.aljazeera.com/xml/rss/all.xml", "intelligence", "Doha media center", 25.285, 51.531, "world-news", "macro-political-risk", ["geopolitics", "conflict", "energy-security"], ["earth.gdelt-global-news-events", "earth.google-news-geopolitical-risk"]),
]
NEWS_AND_TRADING_SOURCES.extend(cftc_source(*spec) for spec in CFTC_SPECS)

COMBINED_CFTC_SPECS = [
    ("earth.cftc-combined-wti-positioning", "CFTC WTI Futures+Options Positioning", "cftc-cot-disaggregated", ['WTI-PHYSICAL -', 'WTI FINANCIAL CRUDE OIL -'], "energy-commodity", "New York Mercantile Exchange", 40.706, -74.011, ['crude-oil', 'options-positioning', 'energy'], ['earth.cftc-wti-crude-positioning', 'earth.keylevels-wti-crude']),
    ("earth.cftc-combined-naturalgas-positioning", "CFTC Natural Gas Futures+Options Positioning", "cftc-cot-disaggregated", ['HENRY HUB -', 'HENRY HUB LAST DAY FIN -'], "energy-commodity", "New York Mercantile Exchange", 40.706, -74.011, ['natural-gas', 'options-positioning', 'energy'], ['earth.cftc-naturalgas-positioning', 'earth.keylevels-natural-gas']),
    ("earth.cftc-combined-gold-positioning", "CFTC Gold Futures+Options Positioning", "cftc-cot-disaggregated", ['GOLD - COMMODITY'], "metals-commodity", "New York Mercantile Exchange", 40.706, -74.011, ['gold', 'options-positioning', 'metals'], ['earth.cftc-gold-positioning', 'earth.options-gold-gld']),
    ("earth.cftc-combined-silver-positioning", "CFTC Silver Futures+Options Positioning", "cftc-cot-disaggregated", ['SILVER - COMMODITY'], "metals-commodity", "New York Mercantile Exchange", 40.706, -74.011, ['silver', 'options-positioning', 'metals'], ['earth.cftc-silver-positioning', 'earth.options-silver-slv']),
    ("earth.cftc-combined-copper-positioning", "CFTC Copper Futures+Options Positioning", "cftc-cot-disaggregated", ['COPPER-'], "metals-commodity", "New York Mercantile Exchange", 40.706, -74.011, ['copper', 'options-positioning', 'metals'], ['earth.cftc-copper-positioning', 'earth.keylevels-copper']),
    ("earth.cftc-combined-corn-positioning", "CFTC Corn Futures+Options Positioning", "cftc-cot-disaggregated", ['CORN -'], "agricultural-commodity", "Chicago Board of Trade", 41.878, -87.632, ['corn', 'options-positioning', 'grain'], ['earth.cftc-corn-positioning', 'earth.keylevels-corn']),
    ("earth.cftc-combined-wheat-positioning", "CFTC Wheat Futures+Options Positioning", "cftc-cot-disaggregated", ['WHEAT-SRW', 'WHEAT-HRW'], "agricultural-commodity", "Chicago Board of Trade", 41.878, -87.632, ['wheat', 'options-positioning', 'grain'], ['earth.cftc-wheat-positioning', 'earth.keylevels-wheat']),
    ("earth.cftc-combined-soybeans-positioning", "CFTC Soybean Futures+Options Positioning", "cftc-cot-disaggregated", ['SOYBEANS -'], "agricultural-commodity", "Chicago Board of Trade", 41.878, -87.632, ['soybeans', 'options-positioning', 'oilseeds'], ['earth.cftc-soybeans-positioning', 'earth.keylevels-soybeans']),
    ("earth.cftc-combined-sp500-positioning", "CFTC S&P 500 Futures+Options Positioning", "cftc-cot-financial", ['E-MINI S&P 500 -', 'MICRO E-MINI S&P 500'], "equity-index", "Chicago Mercantile Exchange", 41.878, -87.632, ['stocks', 'options-positioning', 'risk-sentiment'], ['earth.cftc-sp500-positioning', 'earth.options-sp500-spy']),
    ("earth.cftc-combined-nasdaq-positioning", "CFTC Nasdaq 100 Futures+Options Positioning", "cftc-cot-financial", ['NASDAQ MINI -', 'NASDAQ-100 Consolidated', 'MICRO E-MINI NASDAQ-100'], "equity-index", "Chicago Mercantile Exchange", 41.878, -87.632, ['Nasdaq', 'options-positioning', 'technology'], ['earth.cftc-nasdaq-positioning', 'earth.options-nasdaq-qqq']),
    ("earth.cftc-combined-treasury10y-positioning", "CFTC 10-Year Treasury Futures+Options Positioning", "cftc-cot-financial", ['UST 10Y NOTE -', 'ULTRA UST 10Y -'], "rates", "Chicago Mercantile Exchange", 41.878, -87.632, ['Treasuries', 'options-positioning', 'interest-rates'], ['earth.cftc-treasury-10y-positioning', 'earth.options-treasury-tlt']),
    ("earth.cftc-combined-euro-positioning", "CFTC Euro FX Futures+Options Positioning", "cftc-cot-financial", ['EURO FX -'], "fx", "Chicago Mercantile Exchange", 41.878, -87.632, ['euro', 'options-positioning', 'dollar'], ['earth.cftc-euro-positioning', 'earth.keylevels-euro-usd']),
    ("earth.cftc-combined-yen-positioning", "CFTC Japanese Yen Futures+Options Positioning", "cftc-cot-financial", ['JAPANESE YEN -'], "fx", "Chicago Mercantile Exchange", 41.878, -87.632, ['yen', 'options-positioning', 'dollar'], ['earth.cftc-yen-positioning', 'earth.keylevels-dollar-yen']),
    ("earth.cftc-combined-bitcoin-positioning", "CFTC Bitcoin Futures+Options Positioning", "cftc-cot-financial", ['BITCOIN - CHICAGO'], "crypto", "Chicago Mercantile Exchange", 41.878, -87.632, ['Bitcoin', 'options-positioning', 'crypto'], ['earth.cftc-bitcoin-positioning', 'earth.deribit-bitcoin-options']),
    ("earth.cftc-combined-ethereum-positioning", "CFTC Ethereum Futures+Options Positioning", "cftc-cot-financial", ['ETHER CASH SETTLED -', 'MICRO ETHER  -'], "crypto", "Chicago Mercantile Exchange", 41.878, -87.632, ['Ethereum', 'options-positioning', 'crypto'], ['earth.cftc-ethereum-positioning', 'earth.deribit-ethereum-options']),
]
NEWS_AND_TRADING_SOURCES.extend(cftc_source(*spec, positioning_basis="futures-plus-options") for spec in COMBINED_CFTC_SPECS)
NEWS_AND_TRADING_SOURCES.extend(EXTRA_RSS_SOURCES)



MICROSTRUCTURE_SOURCES = [
    microstructure_source("earth.deribit-bitcoin-options", "Deribit Bitcoin Options Positioning", "Live Deribit Bitcoin nearest-expiry options positioning: call/put open interest, volume ratios, ATM implied volatility, max pain, and significant strike barriers.", "https://www.deribit.com/api/v2/public/get_book_summary_by_currency?currency=BTC&kind=option", "deribit-options", "BTC", "deribit", "Dubai crypto derivatives market", 25.204, 55.271, ["Bitcoin", "crypto-options", "volatility"], ["earth.keylevels-bitcoin", "earth.cftc-bitcoin-positioning", "earth.yahoo-news-bitcoin"], color="#f97316", poll_ms=60000),
    microstructure_source("earth.deribit-ethereum-options", "Deribit Ethereum Options Positioning", "Live Deribit Ethereum nearest-expiry options positioning: call/put open interest, volume ratios, ATM implied volatility, max pain, and significant strike barriers.", "https://www.deribit.com/api/v2/public/get_book_summary_by_currency?currency=ETH&kind=option", "deribit-options", "ETH", "deribit", "Dubai crypto derivatives market", 25.204, 55.271, ["Ethereum", "crypto-options", "volatility"], ["earth.keylevels-bitcoin", "earth.yahoo-news-bitcoin"], color="#8b5cf6", poll_ms=60000),
    microstructure_source("earth.deribit-bitcoin-perpetual", "Deribit Bitcoin Perpetual Positioning", "Live Deribit BTC perpetual futures funding, mark/index basis, open interest, 24-hour volume, liquidity state, key levels, and MSA positioning metadata.", "https://www.deribit.com/api/v2/public/ticker?instrument_name=BTC-PERPETUAL", "deribit-perpetual", "BTC", "deribit", "Dubai crypto derivatives market", 25.204, 55.271, ["Bitcoin", "crypto", "perpetual-futures", "funding-rate", "liquidation-risk"], ["earth.deribit-bitcoin-options", "earth.coinbase-bitcoin-orderbook", "earth.cftc-bitcoin-positioning"], color="#f97316", poll_ms=10000),
    microstructure_source("earth.deribit-ethereum-perpetual", "Deribit Ethereum Perpetual Positioning", "Live Deribit ETH perpetual futures funding, mark/index basis, open interest, 24-hour volume, liquidity state, key levels, and MSA positioning metadata.", "https://www.deribit.com/api/v2/public/ticker?instrument_name=ETH-PERPETUAL", "deribit-perpetual", "ETH", "deribit", "Dubai crypto derivatives market", 25.204, 55.271, ["Ethereum", "crypto", "perpetual-futures", "funding-rate", "liquidation-risk"], ["earth.deribit-ethereum-options", "earth.coinbase-ethereum-orderbook", "earth.cftc-ethereum-positioning"], color="#8b5cf6", poll_ms=10000),
    microstructure_source("earth.deribit-bitcoin-dvol-volatility", "Deribit Bitcoin DVOL Volatility", "Deribit Bitcoin DVOL implied-volatility index with daily range, close momentum, volatility compression/expansion state, key levels, MSA, and crypto/options correlations.", "https://www.deribit.com/api/v2/public/get_volatility_index_data?currency=BTC&start_timestamp={now-unix-ms-minus48h}&end_timestamp={now-unix-ms}&resolution=1D", "deribit-volatility-index", "BTC", "deribit", "Dubai crypto derivatives market", 25.204, 55.271, ["Bitcoin", "DVOL", "implied-volatility", "crypto-options"], ["earth.deribit-bitcoin-options", "earth.deribit-bitcoin-perpetual", "earth.keylevels-bitcoin"], color="#f97316", poll_ms=60000),
    microstructure_source("earth.deribit-ethereum-dvol-volatility", "Deribit Ethereum DVOL Volatility", "Deribit Ethereum DVOL implied-volatility index with daily range, close momentum, volatility compression/expansion state, key levels, MSA, and crypto/options correlations.", "https://www.deribit.com/api/v2/public/get_volatility_index_data?currency=ETH&start_timestamp={now-unix-ms-minus48h}&end_timestamp={now-unix-ms}&resolution=1D", "deribit-volatility-index", "ETH", "deribit", "Dubai crypto derivatives market", 25.204, 55.271, ["Ethereum", "DVOL", "implied-volatility", "crypto-options"], ["earth.deribit-ethereum-options", "earth.deribit-ethereum-perpetual"], color="#8b5cf6", poll_ms=60000),
    microstructure_source("earth.deribit-bitcoin-orderbook-depth", "Deribit Bitcoin Perpetual Order Book", "Live Deribit BTC perpetual top-ten order-book depth, bid/ask imbalance, spread, mark/index relation, open interest, key levels, and short-horizon microstructure metadata.", "https://www.deribit.com/api/v2/public/get_order_book?instrument_name=BTC-PERPETUAL&depth=10", "deribit-orderbook-depth", "BTC", "deribit", "Dubai crypto derivatives market", 25.204, 55.271, ["Bitcoin", "order-book", "liquidity", "market-microstructure"], ["earth.deribit-bitcoin-perpetual", "earth.coinbase-bitcoin-orderbook", "earth.kraken-bitcoin-orderbook"], color="#f97316", poll_ms=10000),
    microstructure_source("earth.deribit-ethereum-orderbook-depth", "Deribit Ethereum Perpetual Order Book", "Live Deribit ETH perpetual top-ten order-book depth, bid/ask imbalance, spread, mark/index relation, open interest, key levels, and short-horizon microstructure metadata.", "https://www.deribit.com/api/v2/public/get_order_book?instrument_name=ETH-PERPETUAL&depth=10", "deribit-orderbook-depth", "ETH", "deribit", "Dubai crypto derivatives market", 25.204, 55.271, ["Ethereum", "order-book", "liquidity", "market-microstructure"], ["earth.deribit-ethereum-perpetual", "earth.coinbase-ethereum-orderbook", "earth.kraken-ethereum-orderbook"], color="#8b5cf6", poll_ms=10000),
    microstructure_source("earth.deribit-bitcoin-futures-term-structure", "Deribit Bitcoin Futures Term Structure", "Live Deribit BTC dated-futures curve versus perpetual reference: contango/backwardation, front/back basis, annualized carry, expiry-level open interest/volume, key levels, and MSA.", "https://www.deribit.com/api/v2/public/get_book_summary_by_currency?currency=BTC&kind=future", "deribit-futures-term-structure", "BTC", "deribit", "Dubai crypto derivatives market", 25.204, 55.271, ["Bitcoin", "futures", "term-structure", "basis", "carry"], ["earth.deribit-bitcoin-perpetual", "earth.deribit-bitcoin-dvol-volatility", "earth.deribit-bitcoin-orderbook-depth"], color="#f97316", poll_ms=10000),
    microstructure_source("earth.deribit-ethereum-futures-term-structure", "Deribit Ethereum Futures Term Structure", "Live Deribit ETH dated-futures curve versus perpetual reference: contango/backwardation, front/back basis, annualized carry, expiry-level open interest/volume, key levels, and MSA.", "https://www.deribit.com/api/v2/public/get_book_summary_by_currency?currency=ETH&kind=future", "deribit-futures-term-structure", "ETH", "deribit", "Dubai crypto derivatives market", 25.204, 55.271, ["Ethereum", "futures", "term-structure", "basis", "carry"], ["earth.deribit-ethereum-perpetual", "earth.deribit-ethereum-dvol-volatility", "earth.deribit-ethereum-orderbook-depth"], color="#8b5cf6", poll_ms=10000),
    microstructure_source("earth.coinbase-bitcoin-orderbook", "Coinbase Bitcoin Order-Book Liquidity", "Live Coinbase BTC-USD order-book spread, one-percent depth, imbalance, and visible bid/ask walls.", "https://api.exchange.coinbase.com/products/BTC-USD/book?level=2", "coinbase-orderbook", "BTC", "coinbase", "San Francisco crypto market", 37.774, -122.419, ["Bitcoin", "liquidity", "market-microstructure"], ["earth.keylevels-bitcoin", "earth.deribit-bitcoin-options"], poll_ms=10000),
    microstructure_source("earth.coinbase-ethereum-orderbook", "Coinbase Ethereum Order-Book Liquidity", "Live Coinbase ETH-USD order-book spread, one-percent depth, imbalance, and visible bid/ask walls.", "https://api.exchange.coinbase.com/products/ETH-USD/book?level=2", "coinbase-orderbook", "ETH", "coinbase", "San Francisco crypto market", 37.774, -122.419, ["Ethereum", "liquidity", "market-microstructure"], ["earth.deribit-ethereum-options"], poll_ms=10000),
    microstructure_source("earth.coinbase-solana-orderbook", "Coinbase Solana Order-Book Liquidity", "Live Coinbase SOL-USD order-book spread, one-percent depth, imbalance, and visible bid/ask walls.", "https://api.exchange.coinbase.com/products/SOL-USD/book?level=2", "coinbase-orderbook", "SOL", "coinbase", "San Francisco crypto market", 37.774, -122.419, ["Solana", "liquidity", "market-microstructure"], ["earth.yahoo-news-bitcoin"], poll_ms=10000),
    microstructure_source("earth.kraken-bitcoin-orderbook", "Kraken Bitcoin Order-Book Liquidity", "Live Kraken XBT/USD order-book spread, one-percent depth, imbalance, and visible bid/ask walls.", "https://api.kraken.com/0/public/Depth?pair=XBTUSD&count=100", "kraken-orderbook", "BTC", "kraken", "London crypto market", 51.507, -0.128, ["Bitcoin", "liquidity", "market-microstructure"], ["earth.coinbase-bitcoin-orderbook", "earth.deribit-bitcoin-options"], poll_ms=10000),
    microstructure_source("earth.kraken-ethereum-orderbook", "Kraken Ethereum Order-Book Liquidity", "Live Kraken ETH/USD order-book spread, one-percent depth, imbalance, and visible bid/ask walls.", "https://api.kraken.com/0/public/Depth?pair=ETHUSD&count=100", "kraken-orderbook", "ETH", "kraken", "London crypto market", 51.507, -0.128, ["Ethereum", "liquidity", "market-microstructure"], ["earth.coinbase-ethereum-orderbook", "earth.deribit-ethereum-options"], poll_ms=10000),
    microstructure_source("earth.kraken-crypto-perpetuals", "Kraken Crypto Perpetual Positioning", "Live Kraken Futures perpetual positioning across the most liquid crypto markets: funding rates and predictions, mark/index basis, spread, volume, open interest, liquidation-risk states, key levels, and MSA metadata.", "https://futures.kraken.com/derivatives/api/v3/tickers", "kraken-perpetuals", "CRYPTO", "kraken", "London crypto market", 51.507, -0.128, ["crypto", "perpetual-futures", "funding-rate", "liquidity", "liquidation-risk"], ["earth.deribit-bitcoin-perpetual", "earth.kraken-bitcoin-orderbook", "earth.coinbase-bitcoin-orderbook"], color="#22d3ee", poll_ms=10000),
    microstructure_source("earth.okx-crypto-swap-liquidity", "OKX Crypto Perpetual Liquidity", "Live OKX USDT perpetual swap liquidity across the highest-turnover crypto markets: spread, 24-hour momentum, estimated quote volume, liquidity states, key levels, MSA, and cross-exchange correlations.", "https://www.okx.com/api/v5/market/tickers?instType=SWAP", "okx-swap-liquidity", "CRYPTO", "okx", "Seychelles crypto derivatives market", -4.6796, 55.492, ["crypto", "perpetual-futures", "liquidity", "market-microstructure"], ["earth.kraken-crypto-perpetuals", "earth.deribit-bitcoin-perpetual", "earth.deribit-ethereum-perpetual"], color="#22d3ee", poll_ms=10000),
    microstructure_source("earth.edge-crypto-liquidations", "Crypto Liquidation Pressure", "Edge or Not aggregated Binance/Bybit liquidation intelligence: market and asset-level long/short forced-flow balances, cascade states, largest liquidations, key levels, MSA, and leverage correlations. Data: Edge or Not.", "https://edgeornot.com/api/liquidations?hours=24", "edge-crypto-liquidations", "CRYPTO", "edge-or-not", "Singapore crypto derivatives market", 1.352, 103.819, ["crypto", "liquidations", "leverage", "forced-flow"], ["earth.deribit-bitcoin-perpetual", "earth.kraken-crypto-perpetuals", "earth.okx-crypto-swap-liquidity"], color="#ef4444", poll_ms=30000),
    microstructure_source("earth.edge-funding-arbitrage", "Cross-Exchange Funding Arbitrage", "Edge or Not cross-exchange perpetual funding spreads across Binance, Bybit, OKX, and BingX: normalized 8h spreads, annualized carry, fees, payback periods, turnover, key levels, MSA, and execution-risk context. Data: Edge or Not.", "https://edgeornot.com/api/funding", "edge-funding-arbitrage", "CRYPTO", "edge-or-not", "Singapore crypto derivatives market", 1.352, 103.819, ["crypto", "funding-rate", "arbitrage", "perpetual-futures"], ["earth.deribit-bitcoin-futures-term-structure", "earth.deribit-ethereum-futures-term-structure", "earth.edge-crypto-liquidations"], color="#f59e0b", poll_ms=30000, license_name="Edge or Not CC BY 4.0 with attribution"),
    microstructure_source("earth.coinbase-spot-liquidity", "Coinbase Spot Liquidity", "Live Coinbase Exchange spot-market turnover, price ranges, concentration, key levels, MSA, and crypto liquidity correlations across the highest-turnover USD/USDC markets.", "https://api.exchange.coinbase.com/products/stats", "coinbase-spot-liquidity", "CRYPTO", "coinbase", "Coinbase San Francisco", 37.792, -122.397, ["crypto", "spot-liquidity", "market-microstructure", "exchange"], ["earth.edge-crypto-liquidations", "earth.edge-funding-arbitrage", "earth.okx-crypto-swap-liquidity"], color="#0052ff", poll_ms=30000),
    microstructure_source("earth.bitstamp-spot-liquidity", "Bitstamp Spot Liquidity", "Live Bitstamp spot-market turnover, spreads, VWAP, price ranges, concentration, key levels, MSA, and cross-exchange crypto liquidity correlations across the highest-turnover USD markets.", "https://www.bitstamp.net/api/v2/ticker/", "bitstamp-spot-liquidity", "CRYPTO", "bitstamp", "Bitstamp Luxembourg crypto market", 49.611, 6.131, ["crypto", "spot-liquidity", "market-microstructure", "exchange"], ["earth.coinbase-spot-liquidity", "earth.edge-crypto-liquidations", "earth.edge-funding-arbitrage"], color="#10b981", poll_ms=30000),
    microstructure_source("earth.bitfinex-spot-liquidity", "Bitfinex Spot Liquidity", "Live Bitfinex spot-market estimated turnover, spreads, price ranges, concentration, key levels, MSA, and cross-exchange crypto liquidity correlations across high-turnover USD markets.", "https://api-pub.bitfinex.com/v2/tickers?symbols=ALL", "bitfinex-spot-liquidity", "CRYPTO", "bitfinex", "Bitfinex Hong Kong crypto market", 22.319, 114.169, ["crypto", "spot-liquidity", "market-microstructure", "exchange"], ["earth.bitstamp-spot-liquidity", "earth.coinbase-spot-liquidity", "earth.edge-crypto-liquidations"], color="#16b981", poll_ms=30000),
    microstructure_source("earth.gateio-futures-positioning", "Gate.io Futures Positioning", "Live Gate.io USDT-perpetual funding, basis, open interest, liquidity, price ranges, key levels, MSA, and cross-exchange derivatives positioning across high-turnover crypto markets.", "https://api.gateio.ws/api/v4/futures/usdt/tickers", "gateio-futures-positioning", "CRYPTO", "gateio", "Singapore crypto derivatives market", 1.352, 103.819, ["crypto", "funding-rate", "open-interest", "perpetual-futures"], ["earth.okx-crypto-swap-liquidity", "earth.edge-funding-arbitrage", "earth.edge-crypto-liquidations"], color="#f97316", poll_ms=30000),
    microstructure_source("earth.htx-futures-positioning", "HTX Futures Positioning", "Live HTX USDT perpetual swap funding, open-interest value, quote turnover, spreads, 24h ranges, key levels, MSA, and cross-exchange derivatives positioning across high-turnover crypto markets.", "https://api.hbdm.com/linear-swap-ex/market/detail/batch_merged", "htx-futures-positioning", "CRYPTO", "htx", "HTX Seychelles crypto derivatives market", -4.679, 55.492, ["crypto", "funding-rate", "open-interest", "perpetual-futures"], ["earth.bitget-futures-positioning", "earth.kucoin-futures-positioning", "earth.mexc-futures-positioning"], color="#1d4ed8", poll_ms=30000),
    microstructure_source("earth.bitget-futures-positioning", "Bitget Futures Positioning", "Live Bitget USDT-perpetual funding, mark/index basis, base-unit open interest, exact quote turnover, spreads, 24h ranges, key levels, MSA, and cross-exchange derivatives positioning across high-turnover crypto markets.", "https://api.bitget.com/api/v2/mix/market/tickers?productType=USDT-FUTURES", "bitget-futures-positioning", "CRYPTO", "bitget", "Bitget Seychelles crypto derivatives market", -4.679, 55.492, ["crypto", "funding-rate", "open-interest", "perpetual-futures"], ["earth.kucoin-futures-positioning", "earth.mexc-futures-positioning", "earth.gateio-futures-positioning"], color="#00f0ff", poll_ms=30000),
    microstructure_source("earth.kucoin-futures-positioning", "KuCoin Futures Positioning", "Live KuCoin USDT-perpetual funding, mark/index basis, contract-multiplier open interest, exact quote turnover, 24h ranges, key levels, MSA, and cross-exchange derivatives positioning across high-turnover crypto markets.", "https://api-futures.kucoin.com/api/v1/contracts/active", "kucoin-futures-positioning", "CRYPTO", "kucoin", "KuCoin Seychelles crypto derivatives market", -4.679, 55.492, ["crypto", "funding-rate", "open-interest", "perpetual-futures"], ["earth.mexc-futures-positioning", "earth.gateio-futures-positioning", "earth.okx-crypto-swap-liquidity"], color="#24ae8f", poll_ms=30000),
    microstructure_source("earth.mexc-futures-positioning", "MEXC Futures Positioning", "Live MEXC USDT-perpetual funding, fair-price basis, open interest, exact quote turnover, spreads, 24h ranges, key levels, MSA, and cross-exchange derivatives positioning across high-turnover crypto markets.", "https://contract.mexc.com/api/v1/contract/ticker", "mexc-futures-positioning", "CRYPTO", "mexc", "MEXC Seychelles crypto derivatives market", -4.619, 55.451, ["crypto", "funding-rate", "open-interest", "perpetual-futures"], ["earth.gateio-futures-positioning", "earth.okx-crypto-swap-liquidity", "earth.edge-crypto-liquidations"], color="#3b82f6", poll_ms=30000),
    microstructure_source("earth.crypto-sentiment-positioning", "Crypto Sentiment Liquidity", "Live global crypto market capitalization, turnover liquidity, Bitcoin/Ethereum dominance, breadth, and Bitcoin-specific fear/greed sentiment with key levels, MSA, and cross-market trading correlations.", "https://api.coingecko.com/api/v3/global", "crypto-sentiment-positioning", "CRYPTO", "coingecko-alternativeme", "CoinGecko Singapore and Alternative.me global crypto aggregation", 1.352, 103.819, ["crypto", "market-sentiment", "liquidity", "dominance"], ["earth.coingecko-derivatives-positioning", "earth.edge-crypto-liquidations", "earth.deribit-bitcoin-dvol-volatility", "earth.deribit-ethereum-dvol-volatility", "earth.coindesk-crypto-news"], color="#a855f7", poll_ms=300000),
    microstructure_source("earth.coingecko-derivatives-positioning", "Crypto Derivatives Positioning", "Live CoinGecko cross-exchange crypto perpetual positioning, estimated open interest, turnover, basis, spread, venue funding context, key levels, and MSA across high-turnover derivatives markets.", "https://api.coingecko.com/api/v3/derivatives", "coingecko-derivatives-positioning", "CRYPTO", "coingecko", "CoinGecko Singapore crypto derivatives aggregation", 1.352, 103.819, ["crypto", "open-interest", "perpetual-futures", "cross-exchange-positioning"], ["earth.htx-futures-positioning", "earth.bitget-futures-positioning", "earth.edge-crypto-liquidations", "earth.deribit-bitcoin-dvol-volatility"], color="#8dc63f", poll_ms=900000),
    microstructure_source("earth.okx-bitcoin-options-greeks", "OKX Bitcoin Options Greeks", "Live OKX Bitcoin option volatility surface and high gamma/vega contract Greeks: ATM volatility, put/call skew, forward key levels, strike levels, delta, gamma, vega, theta, MSA, and crypto derivatives correlations.", "https://www.okx.com/api/v5/public/opt-summary?instType=OPTION&uly=BTC-USD", "okx-options-greeks", "BTC", "okx", "Seychelles crypto derivatives market", -4.6796, 55.492, ["Bitcoin", "options", "Greeks", "volatility", "key-levels"], ["earth.deribit-bitcoin-options", "earth.deribit-bitcoin-orderbook-depth", "earth.okx-crypto-swap-liquidity"], color="#a855f7", poll_ms=30000),
    microstructure_source("earth.okx-ethereum-options-greeks", "OKX Ethereum Options Greeks", "Live OKX Ethereum option volatility surface and high gamma/vega contract Greeks: ATM volatility, put/call skew, forward key levels, strike levels, delta, gamma, vega, theta, MSA, and crypto derivatives correlations.", "https://www.okx.com/api/v5/public/opt-summary?instType=OPTION&uly=ETH-USD", "okx-options-greeks", "ETH", "okx", "Seychelles crypto derivatives market", -4.6796, 55.492, ["Ethereum", "options", "Greeks", "volatility", "key-levels"], ["earth.deribit-ethereum-options", "earth.deribit-ethereum-orderbook-depth", "earth.okx-crypto-swap-liquidity"], color="#a855f7", poll_ms=30000),
    microstructure_source("earth.ecb-euro-fx-reference", "ECB Euro FX Reference Rates", "Official European Central Bank daily euro foreign-exchange reference rates for major currencies, anchored to Frankfurt and correlated with FX key levels and central-bank news.", "https://www.ecb.europa.eu/stats/eurofxref/eurofxref-daily.xml", "ecb-fx", "EUR", "ecb", "European Central Bank Frankfurt", 50.110, 8.682, ["euro", "ECB", "foreign-exchange", "central-banks"], ["earth.keylevels-euro-usd", "earth.keylevels-dollar-yen", "earth.google-news-central-banks-rates"], color="#3b82f6", poll_ms=21600000),
]
NEWS_AND_TRADING_SOURCES.extend(MICROSTRUCTURE_SOURCES)



OFFICIAL_AND_DIRECT_NEWS_SOURCES = [
    rss_news_source("earth.federal-reserve-press", "Federal Reserve Official Releases", "Federal Reserve press releases, FOMC statements, supervision, regulation, and monetary-policy announcements with transparent location inference.", "https://www.federalreserve.gov/feeds/press_all.xml", "economic", "Federal Reserve Washington DC", 38.895, -77.036, "central-banks", "rates", ["Federal-Reserve", "FOMC", "interest-rates", "inflation"], ["earth.treasury-yield-curve", "earth.keylevels-us-10y", "earth.google-news-central-banks-rates"], color="#facc15"),
    rss_news_source("earth.ecb-press", "European Central Bank Official Releases", "European Central Bank press releases, monetary-policy decisions, banking supervision, and eurosystem announcements.", "https://www.ecb.europa.eu/rss/press.html", "economic", "European Central Bank Frankfurt", 50.110, 8.682, "central-banks", "rates", ["ECB", "euro", "interest-rates", "inflation"], ["earth.ecb-euro-fx-reference", "earth.keylevels-euro-usd"], color="#3b82f6"),
    rss_news_source("earth.bank-of-england-news", "Bank of England Official News", "Bank of England monetary-policy, financial-stability, regulation, and market operations announcements.", "https://www.bankofengland.co.uk/rss/news", "economic", "Bank of England London", 51.514, -0.088, "central-banks", "rates", ["Bank-of-England", "sterling", "interest-rates", "inflation"], ["earth.google-news-central-banks-rates", "earth.keylevels-euro-usd"], color="#facc15"),
    rss_news_source("earth.bbc-world-news", "BBC World News", "BBC world headlines geocoded from explicit place mentions for geopolitical and macro risk correlation.", "https://feeds.bbci.co.uk/news/world/rss.xml", "intelligence", "London media center", 51.507, -0.128, "world-news", "macro-political-risk", ["world-news", "geopolitics", "conflict"], ["earth.gdelt-global-news-events", "earth.aljazeera-world-news"]),
    rss_news_source("earth.bbc-business-news", "BBC Business News", "BBC business, markets, energy, trade, technology, and economic headlines correlated with market key levels and world events.", "https://feeds.bbci.co.uk/news/business/rss.xml", "economic", "London financial center", 51.507, -0.128, "business-news", "multi-asset", ["business", "markets", "trade", "energy"], ["earth.google-news-world-markets", "earth.google-news-energy-commodities"]),
    rss_news_source("earth.guardian-world-news", "Guardian World News", "Guardian world headlines geocoded from explicit place mentions for geopolitical and macro risk correlation.", "https://www.theguardian.com/world/rss", "intelligence", "London media center", 51.507, -0.128, "world-news", "macro-political-risk", ["world-news", "geopolitics", "conflict"], ["earth.gdelt-global-news-events", "earth.bbc-world-news"]),
    rss_news_source("earth.guardian-business-news", "Guardian Business News", "Guardian business, economics, markets, energy, labor, and trade headlines correlated with macro and commodity layers.", "https://www.theguardian.com/uk/business/rss", "economic", "London financial center", 51.507, -0.128, "business-news", "multi-asset", ["business", "markets", "trade", "energy"], ["earth.bbc-business-news", "earth.google-news-europe-markets"]),
    rss_news_source("earth.france24-business-news", "France 24 Business News", "France 24 business and economy headlines with European and global market relevance, geocoded when explicit places are mentioned.", "https://www.france24.com/en/business/rss", "economic", "Paris financial center", 48.856, 2.352, "business-news", "multi-asset", ["business", "Europe", "markets", "trade"], ["earth.google-news-europe-markets", "earth.ecb-press"]),
    rss_news_source("earth.eia-press-releases", "EIA Official Energy Releases", "US Energy Information Administration press releases covering petroleum, natural gas, electricity, inventories, and energy-market data relevant to commodity trading.", "https://www.eia.gov/rss/press_rss.xml", "economic", "US Energy Information Administration Washington DC", 38.895, -77.036, "energy", "energy-commodity", ["EIA","oil","natural-gas","inventories"], ["earth.keylevels-wti-crude","earth.keylevels-natural-gas","earth.cftc-wti-crude-positioning"], color="#f97316"),
    rss_news_source("earth.eia-today-energy", "EIA Today in Energy", "US Energy Information Administration daily energy-market analysis covering oil, gas, power, renewables, inventories, trade flows, and infrastructure.", "https://www.eia.gov/rss/todayinenergy.xml", "economic", "US Energy Information Administration Washington DC", 38.895, -77.036, "energy", "energy-commodity", ["EIA","energy-analysis","oil","natural-gas","power"], ["earth.google-news-energy-commodities","earth.wri-power-plants"], color="#f97316"),
    rss_news_source("earth.sec-press-releases", "SEC Official Press Releases", "US Securities and Exchange Commission enforcement, rulemaking, market-structure, disclosure, and investor-protection announcements relevant to equities, crypto, and market integrity.", "https://www.sec.gov/news/pressreleases.rss", "economic", "US Securities and Exchange Commission Washington DC", 38.897, -77.029, "regulation", "equities", ["SEC","regulation","enforcement","market-structure"], ["earth.keylevels-sp500","earth.options-sp500-spy","earth.cnbc-markets-news"], color="#93c5fd"),
    rss_news_source("earth.sec-speeches-statements", "SEC Speeches and Public Statements", "US Securities and Exchange Commission chair, commissioner, and staff speeches plus public statements covering market structure, crypto, disclosure, enforcement priorities, and securities-rulemaking direction.", "https://www.sec.gov/news/speeches.rss", "economic", "US Securities and Exchange Commission Washington DC", 38.897, -77.029, "regulation", "equities", ["SEC", "speeches", "market-structure", "crypto", "disclosure"], ["earth.sec-press-releases", "earth.finra-rule-filings", "earth.options-sp500-spy"], color="#93c5fd"),
    rss_news_source("earth.sec-congressional-testimony", "SEC Congressional Testimony", "US Securities and Exchange Commission congressional testimony covering securities regulation, market structure, enforcement, capital formation, crypto policy, and investor-protection priorities.", "https://www.sec.gov/news/testimony.rss", "economic", "US Securities and Exchange Commission Washington DC", 38.897, -77.029, "regulation", "equities", ["SEC", "testimony", "Congress", "market-structure", "securities-regulation"], ["earth.sec-speeches-statements", "earth.sec-press-releases", "earth.keylevels-sp500"], color="#93c5fd"),
    rss_news_source("earth.federal-reserve-speeches", "Federal Reserve Speeches", "Federal Reserve governor and regional-president speeches covering monetary policy, inflation, labor, banking, liquidity, and financial conditions.", "https://www.federalreserve.gov/feeds/speeches.xml", "economic", "Federal Reserve Washington DC", 38.895, -77.036, "central-banks", "rates", ["Federal-Reserve","speeches","interest-rates","inflation"], ["earth.federal-reserve-press","earth.treasury-yield-curve","earth.cftc-fedfunds-positioning"], color="#facc15"),
    rss_news_source("earth.federal-reserve-testimony", "Federal Reserve Testimony", "Federal Reserve congressional testimony and official policy communications relevant to rates, dollar liquidity, bank regulation, and macro trading.", "https://www.federalreserve.gov/feeds/testimony.xml", "economic", "Federal Reserve Washington DC", 38.895, -77.036, "central-banks", "rates", ["Federal-Reserve","testimony","interest-rates","banking"], ["earth.federal-reserve-speeches","earth.fred-fedfunds"], color="#facc15"),
    rss_news_source("earth.ecb-statistical-releases", "ECB Statistical Releases", "European Central Bank statistical press releases covering euro-area money, credit, banking, balance sheets, securities, and financial-system data.", "https://www.ecb.europa.eu/rss/statpress.html", "economic", "European Central Bank Frankfurt", 50.110, 8.682, "central-banks", "rates", ["ECB","statistics","euro","credit","banking"], ["earth.ecb-press","earth.ecb-euro-fx-reference","earth.keylevels-euro-usd"], color="#3b82f6"),
    rss_news_source("earth.fda-press-releases", "FDA Official Press Releases", "US Food and Drug Administration press releases covering approvals, policy actions, safety decisions, and healthcare-market catalysts correlated with pharmaceutical, biotech, and healthcare equities.", "https://www.fda.gov/about-fda/contact-fda/stay-informed/rss-feeds/press-releases/rss.xml", "economic", "FDA White Oak Maryland", 39.035, -76.982, "healthcare-regulation", "healthcare-equities", ["FDA","drug-approval","healthcare","biotech","regulation"], ["earth.sec-press-releases","earth.nasdaq-earnings-calendar-today","earth.keylevels-sp500"], color="#22c55e"),
    rss_news_source("earth.fda-recalls", "FDA Recalls and Safety Alerts", "US Food and Drug Administration recall, market-withdrawal, and safety-alert headlines affecting food, drug, device, consumer, and healthcare companies.", "https://www.fda.gov/about-fda/contact-fda/stay-informed/rss-feeds/recalls/rss.xml", "economic", "FDA White Oak Maryland", 39.035, -76.982, "product-recalls", "consumer-healthcare-equities", ["FDA","recall","product-safety","consumer","healthcare"], ["earth.fda-press-releases","earth.sec-current-8k-events","earth.google-news-agriculture-food"], color="#ef4444"),
    rss_news_source("earth.fda-medwatch", "FDA MedWatch Safety Alerts", "US FDA MedWatch drug, device, and medical-product safety alerts for healthcare risk events, liability monitoring, and biotech/pharma trading correlation.", "https://www.fda.gov/about-fda/contact-fda/stay-informed/rss-feeds/medwatch/rss.xml", "economic", "FDA White Oak Maryland", 39.035, -76.982, "medical-safety", "healthcare-equities", ["FDA","MedWatch","drug-safety","medical-device","pharma"], ["earth.fda-recalls","earth.sec-current-8k-events","earth.nasdaq-economic-events-today"], color="#22c55e"),
    rss_news_source("earth.doe-press-releases", "US Energy Department Press Releases", "US Department of Energy official announcements covering energy infrastructure, grid investment, nuclear, critical minerals, technology funding, and energy-policy catalysts.", "https://www.energy.gov/rss/press-releases.xml", "economic", "US Department of Energy Washington DC", 38.887, -77.026, "energy-policy", "energy-infrastructure", ["DOE","energy-policy","grid","nuclear","critical-minerals"], ["earth.eia-press-releases","earth.wri-power-plants","earth.caiso-real-time-power-prices"], color="#f97316"),

    rss_news_source("earth.faa-press-releases", "FAA Official Aviation Releases", "US Federal Aviation Administration airspace, safety, certification, airport, and aviation-operations announcements relevant to airlines, aerospace, logistics, and transport disruption correlation.", "https://www.faa.gov/newsroom/press_releases/rss", "economic", "FAA Washington DC", 38.886, -77.022, "aviation-regulation", "transportation-equities", ["FAA","aviation","airlines","airspace","transportation"], ["earth.aviationweather-pireps","earth.aviationweather-metar","earth.google-news-aviation-transport"], color="#38bdf8"),
    rss_news_source("earth.ustr-trade-releases", "USTR Trade Policy Releases", "Office of the US Trade Representative tariffs, trade negotiations, enforcement, supply-chain, and industrial-policy announcements affecting FX, commodities, equities, and global trade.", "https://ustr.gov/rss.xml", "economic", "Office of the US Trade Representative Washington DC", 38.897, -77.038, "trade-policy", "multi-asset", ["USTR","tariffs","trade","supply-chain","industrial-policy"], ["earth.google-news-shipping-supply-chain","earth.google-news-world-markets","earth.treasury-yield-curve"], color="#facc15"),
    rss_news_source("earth.fca-press-releases", "UK FCA Regulatory Releases", "UK Financial Conduct Authority enforcement, market-conduct, crypto, disclosure, and financial-services regulation headlines correlated with UK equities, sterling, crypto, and market integrity.", "https://www.fca.org.uk/news/rss.xml", "economic", "Financial Conduct Authority London", 51.512, -0.099, "financial-regulation", "multi-asset", ["FCA","UK-regulation","markets","crypto","enforcement"], ["earth.esma-official-news","earth.sec-press-releases","earth.keylevels-euro-usd"], color="#3b82f6"),

    rss_news_source("earth.bea-economic-releases", "BEA Official Economic Releases", "US Bureau of Economic Analysis GDP, personal income, inflation, trade, corporate-profits, and regional economic releases relevant to rates, dollar, equities, and macro trading.", "https://apps.bea.gov/rss/rss.xml", "economic", "Bureau of Economic Analysis Washington DC", 38.892, -77.023, "macro-economic-data", "multi-asset", ["BEA","GDP","PCE","inflation","trade"], ["earth.nasdaq-economic-events-today","earth.treasury-yield-curve","earth.fred-fedfunds"], color="#facc15"),
    rss_news_source("earth.ema-official-news", "EMA Official News", "European Medicines Agency official regulatory, safety, approval, and public-health announcements affecting European pharmaceutical, biotech, and healthcare markets.", "https://www.ema.europa.eu/en/news.xml", "economic", "European Medicines Agency Amsterdam", 52.337, 4.872, "healthcare-regulation", "healthcare-equities", ["EMA","drug-approval","Europe","pharma","regulation"], ["earth.fda-press-releases","earth.fca-press-releases","earth.esma-official-news"], color="#22c55e"),
    rss_news_source("earth.ema-human-medicines", "EMA Human Medicine Updates", "European Medicines Agency human-medicine approval, referral, safety, and regulatory-update feed for biotech and pharmaceutical trading catalysts.", "https://www.ema.europa.eu/en/human-medicine-new.xml", "economic", "European Medicines Agency Amsterdam", 52.337, 4.872, "drug-approvals", "healthcare-equities", ["EMA","human-medicines","drug-approval","biotech","pharma"], ["earth.ema-official-news","earth.fda-press-releases","earth.fda-medwatch"], color="#22c55e"),
    rss_news_source("earth.ema-veterinary-medicines", "EMA Veterinary Medicine Updates", "European Medicines Agency veterinary-medicine approvals, safety, and regulatory updates relevant to animal-health pharmaceutical companies.", "https://www.ema.europa.eu/en/veterinary-medicine-new.xml", "economic", "European Medicines Agency Amsterdam", 52.337, 4.872, "animal-health-regulation", "healthcare-equities", ["EMA","veterinary","animal-health","pharma","regulation"], ["earth.ema-human-medicines","earth.fda-press-releases"], color="#22c55e"),
    rss_news_source("earth.ema-events", "EMA Regulatory Events", "European Medicines Agency committee meetings, workshops, and regulatory events that can precede pharmaceutical, biotech, and healthcare-policy catalysts.", "https://www.ema.europa.eu/en/events.xml", "economic", "European Medicines Agency Amsterdam", 52.337, 4.872, "healthcare-regulation-events", "healthcare-equities", ["EMA","committee-meetings","regulatory-events","pharma"], ["earth.ema-official-news","earth.ema-human-medicines"], color="#22c55e"),

]

GLOBAL_MARKET_NEWS_SOURCES = [
    # Official central banks
    google_news_source("earth.bank-of-canada-news", "Bank of Canada News Coverage", "Bank of Canada policy announcements, speeches, research, and market notices via Google News indexing of bankofcanada.ca and financial-press coverage — the direct BoC RSS feeds 403 all non-Googlebot automated access, so coverage is sourced through the index rather than by spoofing.", "economic", 'Bank of Canada', "Bank of Canada Ottawa", 45.421, -75.697, "central-banks", "rates", ["Bank-of-Canada", "Canada", "interest-rates", "inflation"], ["earth.google-news-central-banks-rates", "earth.keylevels-us-10y"], color="#facc15"),
    rss_news_source("earth.rba-media-releases", "Reserve Bank of Australia Media Releases", "Reserve Bank of Australia monetary-policy and operational media releases for Asia-Pacific rates and commodity-market correlation.", "https://www.rba.gov.au/rss/rss-cb-media-releases.xml", "economic", "Reserve Bank of Australia Sydney", -33.868, 151.209, "central-banks", "rates", ["RBA", "Australia", "interest-rates", "commodities"], ["earth.google-news-central-banks-rates", "earth.keylevels-copper", "earth.cftc-copper-positioning"], color="#facc15"),
    rss_news_source("earth.rba-speeches", "Reserve Bank of Australia Speeches", "Reserve Bank of Australia speeches and policy context for rates, currency, and commodity-market analysis.", "https://www.rba.gov.au/rss/rss-cb-speeches.xml", "economic", "Reserve Bank of Australia Sydney", -33.868, 151.209, "central-banks", "rates", ["RBA", "Australia", "interest-rates", "AUD"], ["earth.rba-media-releases", "earth.keylevels-us-10y"], color="#facc15"),
    rss_news_source("earth.bank-of-japan-news", "Bank of Japan Official Updates", "Bank of Japan policy materials, speeches, market operations, research, and payment-system updates for yen, Japan equity, and global rates correlation.", "https://www.boj.or.jp/en/rss/whatsnew.xml", "economic", "Bank of Japan Tokyo", 35.686, 139.765, "central-banks", "rates", ["Bank-of-Japan", "yen", "Japan", "interest-rates"], ["earth.keylevels-dollar-yen", "earth.cftc-yen-positioning", "earth.keylevels-japan-ewj"], color="#facc15"),
    rss_news_source("earth.riksbank-press-releases", "Riksbank Policy Releases", "Sveriges Riksbank monetary-policy decisions, minutes, balance-sheet operations, and financial-stability announcements for Swedish rates, krona, and European macro correlation.", "https://www.riksbank.se/en-gb/rss/press-releases/", "economic", "Sveriges Riksbank Stockholm", 59.329, 18.068, "central-banks", "rates", ["Riksbank", "Sweden", "krona", "interest-rates"], ["earth.ecb-press", "earth.keylevels-euro-usd", "earth.google-news-central-banks-rates"], color="#facc15"),
    rss_news_source("earth.hkma-press-releases", "Hong Kong Monetary Authority Releases", "Hong Kong Monetary Authority press releases covering currency-board operations, Exchange Fund bills, banking regulation, digital assets, and Hong Kong financial-system liquidity.", "https://www.hkma.gov.hk/eng/other-information/rss/rss_press-release.xml", "economic", "Hong Kong Monetary Authority", 22.281, 114.158, "central-banks", "rates", ["HKMA", "Hong-Kong-dollar", "banking", "China", "liquidity"], ["earth.scmp-china-news", "earth.keylevels-dollar-yen", "earth.google-news-asia-pacific-markets"], color="#facc15"),
    rss_news_source("earth.rbi-speeches", "Reserve Bank of India Speeches", "Reserve Bank of India governor and deputy-governor speeches covering monetary policy, inflation, banking, payments, and financial-market development for India macro correlation.", "https://rbi.org.in/speeches_rss.xml", "economic", "Reserve Bank of India Mumbai", 19.076, 72.877, "central-banks", "rates", ["RBI", "India", "rupee", "interest-rates", "inflation"], ["earth.times-of-india-business-news", "earth.hindu-business-news", "earth.google-news-asia-pacific-markets"], color="#facc15", headers={"user-agent":"Mozilla/5.0","accept":"application/rss+xml,application/xml,text/xml,*/*"}),
    rss_news_source("earth.snb-press-releases", "Swiss National Bank Policy Releases", "Swiss National Bank press releases, monetary-policy decisions, financial-ledger work, and official announcements for Swiss-franc and European rates correlation.", "https://www.snb.ch/public/rss/en/pressrel", "economic", "Swiss National Bank Zurich", 47.376, 8.541, "central-banks", "rates", ["SNB", "Swiss-franc", "Switzerland", "interest-rates"], ["earth.cftc-swiss-franc-positioning", "earth.ecb-press", "earth.keylevels-euro-usd"], color="#facc15"),
    rss_news_source("earth.snb-statistical-publications", "SNB Monetary Statistics", "Swiss National Bank statistical publications covering monetary-policy data, banking statistics, balance sheets, and Swiss financial-system liquidity.", "https://www.snb.ch/public/rss/en/statistics", "economic", "Swiss National Bank Zurich", 47.376, 8.541, "central-banks", "rates", ["SNB", "statistics", "Swiss-franc", "liquidity", "banking"], ["earth.snb-press-releases", "earth.cftc-swiss-franc-positioning", "earth.ecb-statistical-releases"], color="#facc15"),
    rss_news_source("earth.snb-exchange-rates", "SNB Reference Exchange Rates", "Swiss National Bank daily reference exchange rates, including euro/Swiss-franc and major currency observations for FX key-level correlation.", "https://www.snb.ch/public/rss/en/exchangeRates", "economic", "Swiss National Bank Zurich", 47.376, 8.541, "fx-reference", "fx", ["SNB", "Swiss-franc", "exchange-rates", "EURCHF"], ["earth.cftc-swiss-franc-positioning", "earth.keylevels-euro-usd", "earth.ecb-euro-fx-reference"], color="#facc15"),
    rss_news_source("earth.snb-interest-rates", "SNB Swiss Interest Rates", "Swiss National Bank Swiss Confederation bond-yield and reference-interest-rate observations for rates curves, duration, and Swiss-franc macro correlation.", "https://www.snb.ch/public/rss/en/interestRates", "economic", "Swiss National Bank Zurich", 47.376, 8.541, "rates-reference", "rates", ["SNB", "Swiss-rates", "bond-yields", "interest-rates"], ["earth.snb-exchange-rates", "earth.ecb-euro-fx-reference", "earth.treasury-yield-curve"], color="#facc15"),
    rss_news_source("earth.norges-bank-press-releases", "Norges Bank Policy Releases", "Norges Bank press releases covering monetary policy, financial stability, balance-sheet operations, and Norwegian financial-system decisions for krone and energy-market correlation.", "https://www.norges-bank.no/en/rss-feeds/Press-releases---Norges-Bank/", "economic", "Norges Bank Oslo", 59.913, 10.752, "central-banks", "rates", ["Norges-Bank", "Norway", "krone", "interest-rates", "energy"], ["earth.cftc-wti-crude-positioning", "earth.ecb-press", "earth.google-news-energy-commodities"], color="#facc15"),
    rss_news_source("earth.norges-bank-speeches", "Norges Bank Speeches", "Norges Bank speeches and policy remarks covering monetary policy, payment systems, financial stability, petroleum wealth, and Norwegian macro conditions.", "https://www.norges-bank.no/en/rss-feeds/Speeches---Norges-Bank/", "economic", "Norges Bank Oslo", 59.913, 10.752, "central-banks", "rates", ["Norges-Bank", "Norway", "krone", "speeches", "interest-rates"], ["earth.norges-bank-press-releases", "earth.google-news-central-banks-rates"], color="#facc15"),
    rss_news_source("earth.bis-media-releases", "BIS Global Banking Releases", "Bank for International Settlements media releases covering Basel Committee standards, central-bank cooperation, payments, financial-market infrastructure, and global banking regulation.", "https://www.bis.org/doclist/all_pressrels.rss", "economic", "Bank for International Settlements Basel", 47.559, 7.588, "central-banks", "bank-equities", ["BIS", "Basel-Committee", "banking-regulation", "payments", "financial-stability"], ["earth.options-financial-xlf", "earth.ecb-press", "earth.federal-reserve-press"], color="#facc15"),
    rss_news_source("earth.bis-fsi-publications", "BIS Research and FSI Publications", "Bank for International Settlements research and Financial Stability Institute publications spanning banking supervision, capital, liquidity, monetary policy, payments, climate, technology, and international macrofinance.", "https://www.bis.org/doclist/bis_fsi_publs.rss", "economic", "Bank for International Settlements Basel", 47.559, 7.588, "central-bank-research", "rates", ["BIS", "FSI", "central-bank-research", "monetary-policy", "international-macrofinance"], ["earth.bis-media-releases", "earth.ecb-statistical-releases", "earth.keylevels-us-10y"], color="#facc15"),
    rss_news_source("earth.bis-management-speeches", "BIS Management Speeches", "Bank for International Settlements management speeches covering global macrofinance, central banking, payments, digital money, financial stability, and international monetary-system risks.", "https://www.bis.org/doclist/mgmtspeeches.rss", "economic", "Bank for International Settlements Basel", 47.559, 7.588, "central-banks", "rates", ["BIS", "central-banks", "payments", "digital-money", "financial-stability"], ["earth.ecb-press", "earth.federal-reserve-speeches", "earth.keylevels-euro-usd"], color="#facc15"),
    rss_news_source("earth.bis-central-bank-speeches", "BIS Central Bank Speeches", "Central-bank governor and official speeches republished by the Bank for International Settlements covering monetary policy, inflation, financial stability, payments, and global rates.", "https://www.bis.org/doclist/cbspeeches.rss", "economic", "Bank for International Settlements Basel", 47.559, 7.588, "central-banks", "rates", ["central-banks", "speeches", "monetary-policy", "inflation", "interest-rates"], ["earth.google-news-central-banks-rates", "earth.keylevels-us-10y", "earth.cftc-fedfunds-positioning"], color="#facc15"),
    rss_news_source("earth.boe-publications", "Bank of England Publications", "Bank of England publications covering monetary analysis, financial stability, banking, markets, and UK macroeconomic research for sterling and rates correlation.", "https://www.bankofengland.co.uk/rss/publications", "economic", "Bank of England London", 51.514, -0.089, "central-banks", "rates", ["Bank-of-England", "publications", "sterling", "UK-rates"], ["earth.bank-of-england-news", "earth.keylevels-euro-usd", "earth.google-news-central-banks-rates"], color="#facc15"),
    rss_news_source("earth.boe-speeches", "Bank of England Speeches", "Bank of England speeches covering monetary policy, inflation, banking, financial stability, payments, and UK market conditions.", "https://www.bankofengland.co.uk/rss/speeches", "economic", "Bank of England London", 51.514, -0.089, "central-banks", "rates", ["Bank-of-England", "speeches", "sterling", "interest-rates"], ["earth.boe-publications", "earth.bank-of-england-news", "earth.ecb-press"], color="#facc15"),
    rss_news_source("earth.boe-statistics", "Bank of England Statistics", "Bank of England statistical releases covering money, credit, banking, interest rates, financial markets, and UK macro-financial conditions.", "https://www.bankofengland.co.uk/rss/statistics", "economic", "Bank of England London", 51.514, -0.089, "central-banks", "rates", ["Bank-of-England", "statistics", "UK-rates", "credit", "banking"], ["earth.boe-publications", "earth.bank-of-england-news", "earth.ecb-statistical-releases"], color="#facc15"),
    rss_news_source("earth.fed-bank-regulation", "Federal Reserve Bank Regulation", "Federal Reserve bank-regulation and supervision announcements covering capital, liquidity, stress tests, bank oversight, and financial-system risk.", "https://www.federalreserve.gov/feeds/press_bcreg.xml", "economic", "Federal Reserve Washington DC", 38.895, -77.036, "banking-regulation", "bank-equities", ["Federal-Reserve", "bank-regulation", "capital", "liquidity", "stress-tests"], ["earth.options-financial-xlf", "earth.fdic-press-releases", "earth.federal-reserve-press"], color="#facc15"),
    rss_news_source("earth.fed-enforcement-actions", "Federal Reserve Enforcement Actions", "Federal Reserve enforcement announcements covering bank supervision failures, penalties, cease-and-desist orders, and financial-institution risk events.", "https://www.federalreserve.gov/feeds/press_enforcement.xml", "economic", "Federal Reserve Washington DC", 38.895, -77.036, "banking-regulation", "bank-equities", ["Federal-Reserve", "enforcement", "banking", "penalties", "supervision"], ["earth.fed-bank-regulation", "earth.occ-news-releases", "earth.options-financial-xlf"], color="#facc15"),
    rss_news_source("earth.fed-monetary-policy", "Federal Reserve Monetary Policy", "Federal Reserve monetary-policy implementation announcements covering FOMC operations, rates, balance-sheet policy, liquidity facilities, and money-market operations.", "https://www.federalreserve.gov/feeds/press_monetary.xml", "economic", "Federal Reserve Washington DC", 38.895, -77.036, "central-banks", "rates", ["Federal-Reserve", "FOMC", "monetary-policy", "interest-rates", "liquidity"], ["earth.federal-reserve-press", "earth.treasury-yield-curve", "earth.cftc-fedfunds-positioning"], color="#facc15"),
    rss_news_source("earth.fed-h10-fx-rates", "Fed H.10 Foreign Exchange Rates", "Federal Reserve H.10 foreign-exchange rate release covering dollar exchange rates, major currency values, and FX macro correlation.", "https://www.federalreserve.gov/feeds/h10.xml", "economic", "Federal Reserve Washington DC", 38.895, -77.036, "fx-reference", "fx", ["Federal-Reserve", "H10", "dollar", "exchange-rates", "FX"], ["earth.ecb-euro-fx-reference", "earth.snb-exchange-rates", "earth.keylevels-euro-usd"], color="#facc15"),
    rss_news_source("earth.fed-h15-interest-rates", "Fed H.15 Selected Interest Rates", "Federal Reserve H.15 selected-interest-rate release covering Treasury yields, commercial paper, corporate bonds, and money-market reference rates.", "https://www.federalreserve.gov/feeds/h15.xml", "economic", "Federal Reserve Washington DC", 38.895, -77.036, "rates-reference", "rates", ["Federal-Reserve", "H15", "Treasury-yields", "interest-rates", "money-markets"], ["earth.treasury-yield-curve", "earth.nyfed-reference-rates", "earth.keylevels-us-10y"], color="#facc15"),
    rss_news_source("earth.cointelegraph-bitcoin-news", "Cointelegraph Bitcoin News", "Cointelegraph Bitcoin-specific market, adoption, mining, derivatives, regulation, and institutional-flow headlines for BTC trading correlation.", "https://cointelegraph.com/rss/tag/bitcoin", "economic", "New York crypto media center", 40.706, -74.011, "crypto-news", "crypto", ["Bitcoin", "BTC", "crypto", "mining", "institutional-flows"], ["earth.keylevels-bitcoin", "earth.deribit-bitcoin-options", "earth.coingecko-derivatives-positioning"], color="#f7931a"),
    rss_news_source("earth.cointelegraph-ethereum-news", "Cointelegraph Ethereum News", "Cointelegraph Ethereum-specific protocol, staking, scaling, DeFi, derivatives, regulation, and institutional-flow headlines for ETH trading correlation.", "https://cointelegraph.com/rss/tag/ethereum", "economic", "New York crypto media center", 40.706, -74.011, "crypto-news", "crypto", ["Ethereum", "ETH", "staking", "DeFi", "crypto"], ["earth.deribit-ethereum-perpetual", "earth.deribit-ethereum-options", "earth.coingecko-derivatives-positioning"], color="#627eea"),
    rss_news_source("earth.cointelegraph-defi-news", "Cointelegraph DeFi News", "Cointelegraph decentralized-finance, exchange, lending, liquidity, tokenization, stablecoin, and smart-contract headlines for crypto-market risk correlation.", "https://cointelegraph.com/rss/tag/defi", "economic", "New York crypto media center", 40.706, -74.011, "defi-news", "crypto", ["DeFi", "DEX", "lending", "stablecoins", "tokenization"], ["earth.edge-crypto-liquidations", "earth.edge-funding-arbitrage", "earth.deribit-ethereum-perpetual"], color="#8b5cf6"),
    rss_news_source("earth.cointelegraph-regulation-news", "Cointelegraph Regulation News", "Cointelegraph crypto regulation, enforcement, legislation, taxation, central-bank, and policy headlines for digital-asset market correlation.", "https://cointelegraph.com/rss/tag/regulation", "economic", "Washington DC policy center", 38.895, -77.036, "crypto-regulation", "crypto", ["crypto-regulation", "enforcement", "legislation", "taxation", "policy"], ["earth.sec-press-releases", "earth.sec-speeches-statements", "earth.keylevels-bitcoin"], color="#93c5fd"),
    rss_news_source("earth.bitcoin-magazine-news", "Bitcoin Magazine News", "Bitcoin Magazine coverage of Bitcoin markets, mining, treasury adoption, Lightning, custody, macro, and policy developments for BTC trading correlation.", "https://bitcoinmagazine.com/feed", "economic", "Nashville Bitcoin media center", 36.162, -86.781, "crypto-news", "crypto", ["Bitcoin", "BTC", "mining", "Lightning", "treasury-adoption"], ["earth.keylevels-bitcoin", "earth.cointelegraph-bitcoin-news", "earth.deribit-bitcoin-dvol-volatility"], color="#f7931a"),
    rss_news_source("earth.ft-alphaville-markets", "FT Alphaville Markets", "Financial Times Alphaville market-structure, macro, credit, banking, crypto, and finance-analysis posts for institutional trading correlation.", "https://ftav.substack.com/feed", "economic", "London financial center", 51.507, -0.128, "market-analysis", "multi-asset", ["markets", "market-structure", "credit", "banking", "macro"], ["earth.bloomberg-markets-news", "earth.treasury-yield-curve", "earth.keylevels-sp500"], color="#facc15"),
    rss_news_source("earth.forbes-business-news", "Forbes Business News", "Forbes business, corporate-strategy, markets, entrepreneurship, energy, technology, and wealth headlines for cross-asset context.", "https://www.forbes.com/business/feed/", "economic", "New York business media center", 40.706, -74.011, "business-news", "multi-asset", ["business", "corporates", "markets", "entrepreneurship", "wealth"], ["earth.cnbc-finance-news", "earth.bloomberg-markets-news", "earth.keylevels-sp500"]),
    rss_news_source("earth.forbes-innovation-news", "Forbes Innovation News", "Forbes innovation, technology, AI, science, transportation, and industrial-transformation headlines for growth-equity and thematic-market correlation.", "https://www.forbes.com/innovation/feed/", "economic", "New York business media center", 40.706, -74.011, "innovation-news", "technology-equities", ["innovation", "technology", "AI", "science", "transportation"], ["earth.forbes-business-news", "earth.options-technology-xlk", "earth.keylevels-nasdaq"]),
    rss_news_source("earth.scmp-business-news", "SCMP Business News", "South China Morning Post business, corporate, finance, trade, technology, and China-market headlines for Asia-Pacific trading correlation.", "https://www.scmp.com/rss/92/feed", "economic", "Hong Kong financial center", 22.319, 114.169, "china-business-news", "asia-pacific-equities", ["China", "Hong-Kong", "business", "finance", "trade"], ["earth.scmp-china-news", "earth.google-news-asia-pacific-markets", "earth.nbs-china-statistical-releases"], color="#ef4444"),
    rss_news_source("earth.scmp-economy-news", "SCMP Economy News", "South China Morning Post China and global economy coverage of growth, trade, property, inflation, policy, and financial-system risk.", "https://www.scmp.com/rss/328461/feed", "economic", "Hong Kong financial center", 22.319, 114.169, "china-macro-news", "china-macro", ["China", "economy", "trade", "property", "inflation", "policy"], ["earth.nbs-china-statistical-releases", "earth.scmp-business-news", "earth.google-news-asia-pacific-markets"], color="#ef4444"),
    rss_news_source("earth.sec-edgar-latest-filings", "SEC EDGAR Latest Filings", "Official SEC EDGAR latest corporate filing stream covering material events, periodic reports, registrations, ownership forms, and offering documents for event-driven trading correlation.", "https://www.sec.gov/cgi-bin/browse-edgar?action=getcurrent&type=&dateb=&owner=include&count=40&search_text=&action=getcurrent&output=atom", "economic", "US Securities and Exchange Commission Washington DC", 38.897, -77.029, "corporate-filings", "equities", ["SEC", "EDGAR", "corporate-filings", "8-K", "10-K", "offerings"], ["earth.sec-press-releases", "earth.sec-speeches-statements", "earth.keylevels-sp500"], color="#93c5fd", headers={"user-agent": "WorldWideView data integration contact@worldwideview.dev"}),
    rss_news_source("earth.investing-market-news", "Investing.com Market News", "Investing.com cross-asset market headlines covering equities, macro, commodities, currencies, and trading catalysts.", "https://www.investing.com/rss/news.rss", "economic", "New York financial center", 40.706, -74.011, "markets-news", "multi-asset", ["markets", "equities", "macro", "commodities", "currencies"], ["earth.keylevels-sp500", "earth.cnbc-markets-news", "earth.bloomberg-markets-news"], color="#facc15"),
    rss_news_source("earth.investing-commodities-news", "Investing.com Commodities News", "Investing.com commodity and futures headlines covering energy, metals, agriculture, shipping, inflation, and supply shocks.", "https://www.investing.com/rss/news_11.rss", "economic", "New York commodity media center", 40.706, -74.011, "commodities-news", "commodity-complex", ["commodities", "energy", "metals", "agriculture", "futures"], ["earth.cftc-gold-positioning", "earth.cftc-wti-crude-positioning", "earth.ft-commodities-news"], color="#f97316"),
    rss_news_source("earth.investing-economy-news", "Investing.com Economy News", "Investing.com global macro, central-bank, inflation, labor, growth, fiscal, and geopolitical economy headlines for rates and cross-asset correlation.", "https://www.investing.com/rss/news_14.rss", "economic", "New York financial center", 40.706, -74.011, "macro-news", "multi-asset", ["economy", "central-banks", "inflation", "labor", "growth"], ["earth.federal-reserve-press", "earth.treasury-yield-curve", "earth.cnbc-economy-news"], color="#facc15"),
    rss_news_source("earth.investing-forex-news", "Investing.com Forex News", "Investing.com foreign-exchange headlines covering dollar, euro, yen, yuan, emerging-market currencies, rates, and central-bank catalysts.", "https://www.investing.com/rss/news_1.rss", "economic", "New York FX media center", 40.706, -74.011, "fx-news", "fx", ["forex", "currencies", "dollar", "yen", "euro", "central-banks"], ["earth.keylevels-dollar-yen", "earth.keylevels-euro-usd", "earth.fed-h10-fx-rates"], color="#38bdf8"),
    rss_news_source("earth.investing-stock-news", "Investing.com Stock Market News", "Investing.com equity-market headlines covering index moves, earnings, sectors, IPOs, analyst calls, and corporate catalysts.", "https://www.investing.com/rss/news_25.rss", "economic", "New York financial center", 40.706, -74.011, "equities-news", "equities", ["stocks", "equities", "earnings", "IPOs", "analyst-calls"], ["earth.keylevels-sp500", "earth.options-sp500-spy", "earth.investing-market-news"], color="#facc15"),
    rss_news_source("earth.fsa-japan-en-news", "Japan FSA English Notices", "Japan Financial Services Agency English notices covering financial regulation, securities, banking, crypto-assets, market supervision, and policy for Japan-market correlation.", "https://www.fsa.go.jp/fsaEnNewsList_rss2.xml", "economic", "Japan Financial Services Agency Tokyo", 35.676, 139.650, "financial-regulation", "japan-equities", ["Japan", "FSA", "financial-regulation", "securities", "banking", "crypto-assets"], ["earth.bank-of-japan-news", "earth.keylevels-dollar-yen", "earth.options-japan-ewj"], color="#ef4444"),
    rss_news_source("earth.fsa-japan-news", "Japan FSA Notices", "Japan Financial Services Agency Japanese notices covering financial regulation, securities, banking, insurance, crypto-assets, enforcement, and market supervision.", "https://www.fsa.go.jp/fsaNewsListAll_rss2.xml", "economic", "Japan Financial Services Agency Tokyo", 35.676, 139.650, "financial-regulation", "japan-equities", ["Japan", "FSA", "financial-regulation", "securities", "banking", "crypto-assets"], ["earth.fsa-japan-en-news", "earth.bank-of-japan-news", "earth.nikkei-asia-news"], color="#ef4444"),
    rss_news_source("earth.japan-mof-news", "Japan Ministry of Finance News", "Japan Ministry of Finance official news covering debt management, JGB issuance, fiscal policy, foreign-exchange operations, customs, taxation, and international finance.", "https://www.mof.go.jp/english/news.rss", "economic", "Japan Ministry of Finance Tokyo", 35.676, 139.650, "sovereign-fiscal-policy", "japan-rates", ["Japan", "MOF", "JGBs", "fiscal-policy", "foreign-exchange", "taxation"], ["earth.bank-of-japan-news", "earth.keylevels-dollar-yen", "earth.fsa-japan-en-news"], color="#ef4444"),
    rss_news_source("earth.hankyung-it-news", "Hankyung IT News", "Korea Economic Daily IT coverage of semiconductors, electronics, platforms, artificial intelligence, telecommunications, and Korean technology-sector catalysts.", "https://www.hankyung.com/feed/it", "economic", "Seoul technology center", 37.566, 126.978, "korean-technology-news", "technology-equities", ["South-Korea", "technology", "semiconductors", "electronics", "AI", "telecommunications"], ["earth.hankyung-finance-news", "earth.itworld-korea-technology-news", "earth.zdnet-korea-technology-news"], color="#38bdf8"),
    rss_news_source("earth.hankyung-real-estate-news", "Hankyung Real Estate News", "Korea Economic Daily real-estate coverage of housing, construction, mortgage credit, property policy, developers, and Korean macro-financial risk.", "https://www.hankyung.com/feed/realestate", "economic", "Seoul financial center", 37.566, 126.978, "real-estate-news", "asia-pacific-rates", ["South-Korea", "real-estate", "housing", "construction", "mortgage-credit", "property-policy"], ["earth.hankyung-economy-news", "earth.asiae-economy-news"], color="#38bdf8"),
    rss_news_source("earth.korea-herald-national-news", "Korea Herald National News", "Korea Herald national political, policy, social, infrastructure, and economic headlines for South Korea macro and geopolitical risk correlation.", "https://www.koreaherald.com/rss/kh_National", "intelligence", "Seoul media center", 37.566, 126.978, "korean-national-news", "macro-political-risk", ["South-Korea", "politics", "policy", "infrastructure", "society"], ["earth.korea-herald-business-news", "earth.korea-herald-world-news"], color="#38bdf8"),
    rss_news_source("earth.sec-public-announcements", "SEC Public Announcements", "US Securities and Exchange Commission structured public announcements covering meetings, deadlines, investor alerts, operational notices, and market-regulation updates.", "https://www.sec.gov/structureddata/article/announcement.rss", "economic", "US Securities and Exchange Commission Washington DC", 38.897, -77.029, "regulation", "equities", ["SEC", "regulation", "announcements", "investor-alerts", "market-structure"], ["earth.sec-press-releases", "earth.sec-edgar-latest-filings", "earth.finra-regulatory-notices"], color="#93c5fd", headers={"user-agent": "WorldWideView data integration contact@worldwideview.dev"}),
    rss_news_source("earth.bis-statistical-release-calendar", "BIS Statistical Release Calendar", "Bank for International Settlements statistical release calendar covering exchange rates, credit, banking, debt securities, derivatives, property, and international macro-financial datasets.", "https://data.bis.org/feed.xml", "economic", "Bank for International Settlements Basel", 47.559, 7.588, "central-bank-statistics", "rates", ["BIS", "statistics", "exchange-rates", "credit", "banking", "debt-securities"], ["earth.bis-fsi-publications", "earth.bis-media-releases", "earth.fed-h10-fx-rates"], color="#facc15"),
    rss_news_source("earth.bank-of-japan-japanese-news", "Bank of Japan Japanese Notices", "Bank of Japan Japanese notices covering monetary policy, market operations, statistics, payments, speeches, and financial-system developments.", "https://www.boj.or.jp/rss/whatsnew.xml", "economic", "Bank of Japan Tokyo", 35.686, 139.769, "central-banks", "japan-rates", ["Bank-of-Japan", "monetary-policy", "JGBs", "yen", "market-operations"], ["earth.bank-of-japan-news", "earth.japan-mof-news", "earth.keylevels-dollar-yen"], color="#ef4444"),
    google_news_source("earth.bank-of-canada-press", "Bank of Canada Policy and Markets Coverage", "Bank of Canada monetary policy, balance-sheet operations, and financial-system announcements via Google News — replaces the direct press feed that hard-blocks automated access.", "economic", 'Bank of Canada interest rate decision', "Bank of Canada Ottawa", 45.421, -75.697, "central-banks", "rates", ["Bank-of-Canada", "monetary-policy", "Canadian-rates", "market-operations", "financial-system"], ["earth.bank-of-canada-news", "earth.cftc-canadian-dollar-positioning", "earth.treasury-yield-curve"], color="#facc15"),
    worldbank_news_source("earth.worldbank-press-releases", "World Bank Press Releases", "World Bank press releases covering development finance, growth, debt, poverty, infrastructure, climate, and country macro risk.", "Press Release", "World Bank Washington DC", 38.897, -77.036, ["World-Bank", "development-finance", "growth", "debt", "poverty", "infrastructure"], ["earth.un-news", "earth.reliefweb-humanitarian-updates", "earth.google-news-central-banks-rates"], color="#38bdf8"),
    worldbank_news_source("earth.worldbank-feature-stories", "World Bank Feature Stories", "World Bank feature stories covering country development, energy, infrastructure, food security, jobs, climate adaptation, and logistic disruption.", "Feature Story", "World Bank Washington DC", 38.897, -77.036, ["World-Bank", "development", "infrastructure", "energy", "food-security", "jobs"], ["earth.worldbank-press-releases", "earth.reliefweb-humanitarian-updates", "earth.gdacs-alerts"], color="#38bdf8"),
    worldbank_news_source("earth.worldbank-publications", "World Bank Publications", "World Bank publications covering country economic updates, development research, trade, poverty, debt, infrastructure, and macro-policy analysis.", "Publication", "World Bank Washington DC", 38.897, -77.036, ["World-Bank", "publications", "economic-updates", "trade", "debt", "macro-policy"], ["earth.worldbank-press-releases", "earth.bis-fsi-publications", "earth.google-news-central-banks-rates"], color="#38bdf8"),
    worldbank_news_source("earth.worldbank-statements", "World Bank Statements", "World Bank official statements and speeches covering global development policy, financing, debt sustainability, crisis response, and institutional governance.", "Statement", "World Bank Washington DC", 38.897, -77.036, ["World-Bank", "statements", "development-policy", "debt-sustainability", "crisis-response"], ["earth.worldbank-press-releases", "earth.un-news", "earth.bis-media-releases"], color="#38bdf8"),
    worldbank_indicator_source("earth.worldbank-gdp-growth", "World Bank GDP Growth", "Annual GDP growth observations across World Bank economies for country macro momentum, capital-flow, commodity-demand, and sovereign-risk correlation.", "NY.GDP.MKTP.KD.ZG", "GDP growth (annual %)", "percent", ["World-Bank", "GDP", "growth", "macro-momentum", "country-risk"], ["earth.worldbank-publications", "earth.google-news-central-banks-rates", "earth.fred-gdpc1"]),
    worldbank_indicator_source("earth.worldbank-inflation-cpi", "World Bank Consumer Inflation", "Annual consumer-price inflation observations across World Bank economies for inflation-regime, rates, FX, commodity, and sovereign-risk correlation.", "FP.CPI.TOTL.ZG", "Inflation, consumer prices (annual %)", "percent", ["World-Bank", "inflation", "CPI", "rates", "FX", "country-risk"], ["earth.fred-cpilfesl", "earth.google-news-central-banks-rates", "earth.worldbank-publications"]),
    worldbank_indicator_source("earth.worldbank-unemployment", "World Bank Unemployment", "Annual unemployment observations across World Bank economies for labor-market stress, consumer demand, political risk, and macro-cycle correlation.", "SL.UEM.TOTL.ZS", "Unemployment, total (% of labor force)", "percent", ["World-Bank", "unemployment", "labor-market", "consumer-demand", "political-risk"], ["earth.fred-unrate", "earth.worldbank-publications", "earth.google-news-central-banks-rates"]),
    worldbank_indicator_source("earth.worldbank-current-account", "World Bank Current Account Balance", "Current-account balance as a share of GDP across World Bank economies for external imbalance, FX, sovereign-credit, and capital-flow correlation.", "BN.CAB.XOKA.GD.ZS", "Current account balance (% of GDP)", "percent", ["World-Bank", "current-account", "external-balance", "FX", "sovereign-risk"], ["earth.worldbank-publications", "earth.google-news-central-banks-rates", "earth.ecb-euro-fx-reference"]),
    worldbank_indicator_source("earth.worldbank-fdi-inflows", "World Bank FDI Inflows", "Foreign direct investment net inflows as a share of GDP across World Bank economies for capital-flow, growth, geopolitical-risk, and emerging-market correlation.", "BX.KLT.DINV.WD.GD.ZS", "Foreign direct investment, net inflows (% of GDP)", "percent", ["World-Bank", "FDI", "capital-flows", "emerging-markets", "growth"], ["earth.worldbank-publications", "earth.worldbank-gdp-growth", "earth.google-news-central-banks-rates"]),
    worldbank_indicator_source("earth.worldbank-government-debt", "World Bank Government Debt", "Central government debt as a share of GDP across World Bank economies for fiscal-sustainability, sovereign-credit, rates, and crisis-risk correlation.", "GC.DOD.TOTL.GD.ZS", "Central government debt, total (% of GDP)", "percent", ["World-Bank", "government-debt", "fiscal-risk", "sovereign-credit", "rates"], ["earth.worldbank-current-account", "earth.google-news-central-banks-rates", "earth.bis-media-releases"]),
    worldbank_indicator_source("earth.worldbank-exports-gdp", "World Bank Exports Share of GDP", "Exports of goods and services as a share of GDP across World Bank economies for trade exposure, commodity demand, tariff shock, and supply-chain correlation.", "NE.EXP.GNFS.ZS", "Exports of goods and services (% of GDP)", "percent", ["World-Bank", "exports", "trade-exposure", "supply-chain", "tariffs"], ["earth.ustr-trade-releases", "earth.worldbank-publications", "earth.gdacs-alerts"]),
    worldbank_indicator_source("earth.worldbank-imports-gdp", "World Bank Imports Share of GDP", "Imports of goods and services as a share of GDP across World Bank economies for demand exposure, input-cost, energy, food-security, and supply-chain correlation.", "NE.IMP.GNFS.ZS", "Imports of goods and services (% of GDP)", "percent", ["World-Bank", "imports", "trade-exposure", "supply-chain", "energy", "food-security"], ["earth.ustr-trade-releases", "earth.worldbank-publications", "earth.reliefweb-humanitarian-updates"]),
    rss_news_source("earth.wsj-markets-news", "Wall Street Journal Markets News", "Wall Street Journal markets coverage of equities, rates, commodities, FX, volatility, earnings, and cross-asset trading catalysts.", "https://feeds.a.dj.com/rss/RSSMarketsMain.xml", "economic", "New York Financial District", 40.707, -74.011, "global-markets", "multi-asset", ["markets", "equities", "rates", "commodities", "FX", "volatility"], ["earth.cnbc-investing-news", "earth.ft-alphaville-markets", "earth.investing-market-news", "earth.deribit-bitcoin-dvol-volatility"], color="#111827"),
    rss_news_source("earth.wsj-world-news", "Wall Street Journal World News", "Wall Street Journal world coverage of geopolitics, policy, conflict, sanctions, trade, energy security, and macro-sensitive global events.", "https://feeds.a.dj.com/rss/RSSWorldNews.xml", "intelligence", "New York Financial District", 40.707, -74.011, "global-markets", "geopolitical-risk", ["geopolitics", "policy", "conflict", "sanctions", "trade", "energy-security"], ["earth.aljazeera-world-news", "earth.ft-alphaville-markets", "earth.reliefweb-humanitarian-updates"], color="#111827"),
    rss_news_source("earth.wsj-us-business-news", "Wall Street Journal US Business News", "Wall Street Journal US business coverage of corporate earnings, industrial strategy, labor, consumer demand, regulation, and sector-level trading catalysts.", "https://feeds.a.dj.com/rss/WSJcomUSBusiness.xml", "economic", "New York Financial District", 40.707, -74.011, "global-markets", "equities", ["business", "earnings", "labor", "consumer-demand", "regulation"], ["earth.cnbc-investing-news", "earth.nasdaq-current-headlines", "earth.sec-edgar-latest-filings"], color="#111827"),
    rss_news_source("earth.wsj-technology-news", "Wall Street Journal Technology News", "Wall Street Journal technology coverage of AI, semiconductors, platform competition, cybersecurity, venture capital, and technology-equity catalysts.", "https://feeds.a.dj.com/rss/RSSWSJD.xml", "cyber", "San Francisco Technology Hub", 37.7749, -122.4194, "technology-equities", "equities", ["technology", "AI", "semiconductors", "cybersecurity", "venture-capital"], ["earth.cnbc-investing-news", "earth.nasdaq-current-headlines", "earth.deribit-bitcoin-dvol-volatility"], color="#111827"),
    rss_news_source("earth.marketwatch-marketpulse-news", "MarketWatch Market Pulse News", "MarketWatch market pulse coverage of intraday equities, rates, commodities, currencies, earnings, and US trading sentiment.", "https://feeds.marketwatch.com/marketwatch/marketpulse/", "economic", "New York Financial District", 40.707, -74.011, "global-markets", "multi-asset", ["MarketWatch", "market-pulse", "equities", "rates", "commodities", "currencies"], ["earth.marketwatch-topstories-news", "earth.cnbc-investing-news", "earth.investing-market-news"], color="#10b981"),
    rss_news_source("earth.axios-global-news", "Axios Global News", "Axios coverage of fast-moving business, policy, technology, energy, geopolitical, and macro-sensitive developments.", "https://www.axios.com/feeds/feed.rss", "intelligence", "Washington DC", 38.907, -77.037, "global-markets", "multi-asset", ["business", "policy", "technology", "energy", "geopolitics", "macro"], ["earth.wsj-world-news", "earth.cnbc-investing-news", "earth.reliefweb-humanitarian-updates"], color="#2563eb"),
    rss_news_source("earth.fortune-business-news", "Fortune Business News", "Fortune coverage of global companies, leadership, finance, technology, labor, macroeconomic trends, and corporate trading catalysts.", "https://fortune.com/feed/", "economic", "New York Financial District", 40.707, -74.011, "global-markets", "equities", ["business", "finance", "technology", "labor", "macroeconomics", "corporate-catalysts"], ["earth.wsj-us-business-news", "earth.forbes-business-news", "earth.nasdaq-current-headlines"], color="#f59e0b"),
    rss_news_source("earth.businessinsider-markets-news", "Business Insider Markets News", "Business Insider markets coverage of equities, crypto, commodities, rates, volatility, positioning, and investor sentiment.", "https://markets.businessinsider.com/rss/news", "economic", "New York Financial District", 40.707, -74.011, "global-markets", "multi-asset", ["markets", "equities", "crypto", "commodities", "rates", "investor-sentiment"], ["earth.investing-market-news", "earth.cnbc-investing-news", "earth.deribit-bitcoin-dvol-volatility"], color="#ef4444"),
    rss_news_source("earth.economist-finance-economics", "Economist Finance and Economics", "Economist finance and economics analysis of macro regimes, inflation, rates, currencies, fiscal policy, banking, trade, and global market structure.", "https://www.economist.com/finance-and-economics/rss.xml", "economic", "London Financial District", 51.5136, -0.098, "global-macro", "macro-political-risk", ["finance", "economics", "inflation", "rates", "currencies", "fiscal-policy", "banking"], ["earth.ft-alphaville-markets", "earth.worldbank-publications", "earth.bis-media-releases"], color="#dc2626"),
    rss_news_source("earth.economist-international-news", "Economist International News", "Economist international analysis of geopolitics, conflict, energy security, sanctions, elections, trade, and macro-political transmission into markets.", "https://www.economist.com/international/rss.xml", "intelligence", "London Financial District", 51.5136, -0.098, "geopolitical-risk", "macro-political-risk", ["geopolitics", "conflict", "energy-security", "sanctions", "elections", "trade"], ["earth.economist-finance-economics", "earth.reliefweb-humanitarian-updates", "earth.ustr-trade-releases"], color="#dc2626"),
    rss_news_source("earth.economist-business-news", "Economist Business News", "Economist business analysis of corporate strategy, industrial policy, technology, labor, supply chains, competition, and sector-level market catalysts.", "https://www.economist.com/business/rss.xml", "economic", "London Financial District", 51.5136, -0.098, "global-markets", "equities", ["business", "corporate-strategy", "industrial-policy", "technology", "supply-chain", "competition"], ["earth.wsj-us-business-news", "earth.economist-finance-economics", "earth.nasdaq-current-headlines"], color="#dc2626"),
    rss_news_source("earth.seekingalpha-market-currents", "Seeking Alpha Market Currents", "Seeking Alpha market currents covering rapid equities, macro, earnings, commodities, rates, crypto, and positioning catalysts.", "https://seekingalpha.com/market_currents.xml", "economic", "New York Financial District", 40.707, -74.011, "global-markets", "multi-asset", ["markets", "equities", "earnings", "commodities", "rates", "crypto"], ["earth.cnbc-investing-news", "earth.investing-market-news", "earth.deribit-bitcoin-dvol-volatility"], color="#f97316"),
    rss_news_source("earth.seekingalpha-analysis-news", "Seeking Alpha Analysis News", "Seeking Alpha analysis and contributor research covering equities, sectors, macro, commodities, earnings, valuation, and positioning themes.", "https://seekingalpha.com/feed.xml", "economic", "New York Financial District", 40.707, -74.011, "global-markets", "equities", ["analysis", "equities", "sectors", "macro", "commodities", "valuation"], ["earth.seekingalpha-market-currents", "earth.cnbc-investing-news", "earth.nasdaq-current-headlines"], color="#f97316"),
    rss_news_source("earth.zerohedge-market-news", "ZeroHedge Market News", "ZeroHedge coverage of market positioning, macro liquidity, rates, commodities, geopolitics, credit stress, volatility, and contrarian trading catalysts.", "https://cms.zerohedge.com/fullrss2.xml", "economic", "New York Financial District", 40.707, -74.011, "global-markets", "multi-asset", ["market-positioning", "macro-liquidity", "rates", "commodities", "geopolitics", "credit-stress"], ["earth.ft-alphaville-markets", "earth.ft-alphaville-markets", "earth.deribit-bitcoin-dvol-volatility"], color="#facc15"),
    rss_news_source("earth.oilprice-energy-news", "OilPrice Energy News", "OilPrice coverage of crude oil, natural gas, refined products, OPEC, energy security, sanctions, shale, renewables, and commodity-market catalysts.", "https://oilprice.com/rss/main", "economic", "Houston Energy Hub", 29.7604, -95.3698, "energy-commodities", "commodities", ["oil", "natural-gas", "OPEC", "energy-security", "sanctions", "refined-products"], ["earth.google-news-energy-commodities", "earth.gdacs-alerts", "earth.worldbank-imports-gdp"], color="#f59e0b"),
    rss_news_source("earth.freightwaves-logistics-news", "FreightWaves Logistics News", "FreightWaves coverage of trucking, ocean freight, rail, air cargo, warehousing, freight rates, supply chains, and logistics-capacity shocks.", "https://www.freightwaves.com/feed", "infrastructure", "Chattanooga Freight Hub", 35.0456, -85.3097, "supply-chain-logistics", "commodities", ["freight", "trucking", "ocean-shipping", "rail", "air-cargo", "supply-chain"], ["earth.google-news-energy-commodities", "earth.naturalearth-ports", "earth.worldbank-exports-gdp"], color="#06b6d4"),
    rss_news_source("earth.gcaptain-maritime-news", "gCaptain Maritime News", "gCaptain maritime coverage of shipping casualties, port disruption, vessel operations, maritime security, offshore energy, sanctions, and global trade routes.", "https://gcaptain.com/feed/", "maritime", "New York Harbor", 40.6892, -74.0445, "maritime-logistics", "commodities", ["maritime", "shipping", "ports", "vessel-casualties", "offshore-energy", "trade-routes"], ["earth.freightwaves-logistics-news", "earth.gdacs-alerts", "earth.naturalearth-ports"], color="#0284c7"),
    rss_news_source("earth.hellenic-shipping-news", "Hellenic Shipping News", "Hellenic Shipping News coverage of dry bulk, tankers, containers, freight rates, shipbuilding, marine fuels, commodities, and maritime trade.", "https://www.hellenicshippingnews.com/feed/", "maritime", "Piraeus Port", 37.947, 23.637, "maritime-logistics", "commodities", ["dry-bulk", "tankers", "containers", "freight-rates", "shipbuilding", "marine-fuels"], ["earth.gcaptain-maritime-news", "earth.freightwaves-logistics-news", "earth.oilprice-energy-news"], color="#0ea5e9"),
    rss_news_source("earth.splash247-shipping-news", "Splash247 Shipping News", "Splash247 coverage of global shipping, containers, tankers, dry bulk, ports, decarbonization, sanctions, freight markets, and maritime supply chains.", "https://splash247.com/feed/", "maritime", "Singapore Port", 1.2644, 103.84, "maritime-logistics", "commodities", ["shipping", "containers", "tankers", "dry-bulk", "ports", "freight-markets"], ["earth.hellenic-shipping-news", "earth.freightwaves-logistics-news", "earth.adsb-singapore-cargo-traffic"], color="#2563eb"),
    rss_news_source("earth.noaa-research-news", "NOAA Research News", "NOAA research and science announcements covering climate, oceans, weather, fisheries, atmospheric risk, and environment-sensitive commodity and insurance catalysts.", "https://www.noaa.gov/news-release/rss.xml", "intelligence", "NOAA Washington DC", 38.895, -77.036, "climate-environment", "commodities", ["NOAA", "climate", "oceans", "weather", "fisheries", "atmospheric-risk"], ["earth.noaa-nws-active-alerts", "earth.noaa-ndbc-buoys", "earth.gdacs-alerts"], color="#0ea5e9"),
    rss_news_source("earth.doe-energy-news", "Department of Energy News", "US Department of Energy general news covering energy security, grid infrastructure, nuclear, critical minerals, hydrogen, batteries, renewables, and industrial-policy catalysts.", "https://www.energy.gov/rss/news.xml", "infrastructure", "US Department of Energy Washington DC", 38.886, -77.022, "energy-commodities", "commodities", ["energy-security", "grid", "nuclear", "critical-minerals", "hydrogen", "batteries", "renewables"], ["earth.doe-press-releases", "earth.eia-today-energy", "earth.worldbank-imports-gdp"], color="#f59e0b"),
    rss_news_source("earth.usda-nass-news", "USDA NASS Agricultural Statistics News", "USDA National Agricultural Statistics Service releases covering crop production, grain stocks, livestock, acreage, yields, prices, and agricultural commodity supply catalysts.", "https://www.nass.usda.gov/rss/news.xml", "economic", "USDA Washington DC", 38.888, -77.031, "agricultural-commodities", "commodities", ["USDA", "NASS", "crop-production", "grain-stocks", "livestock", "acreage", "yields"], ["earth.google-news-energy-commodities", "earth.noaa-research-news", "earth.worldbank-imports-gdp"], color="#84cc16"),
    rss_news_source("earth.agfunder-foodtech-news", "AgFunder FoodTech News", "AgFunder coverage of agricultural technology, food systems, alternative proteins, farm robotics, agtech investment, and agricultural supply-chain innovation.", "https://agfundernews.com/feed", "economic", "San Francisco Technology Hub", 37.7749, -122.4194, "agricultural-commodities", "equities", ["agtech", "foodtech", "alternative-proteins", "farm-robotics", "investment", "supply-chain"], ["earth.usda-nass-news", "earth.wsj-technology-news", "earth.worldbank-imports-gdp"], color="#22c55e"),
    rss_news_source("earth.beefcentral-livestock-news", "Beef Central Livestock News", "Beef Central coverage of cattle markets, livestock supply, meat processing, grazing conditions, exports, biosecurity, and protein commodity catalysts.", "https://www.beefcentral.com/feed/", "economic", "Brisbane Agricultural Markets", -27.4698, 153.0251, "agricultural-commodities", "commodities", ["cattle", "livestock", "meat-processing", "grazing", "exports", "biosecurity"], ["earth.usda-nass-news", "earth.reliefweb-humanitarian-updates", "earth.worldbank-exports-gdp"], color="#a16207"),
    rss_news_source("earth.graincentral-grain-news", "Grain Central Grain News", "Grain Central coverage of wheat, barley, canola, pulses, grain prices, harvests, storage, logistics, exports, and Australian agricultural commodity markets.", "https://www.graincentral.com/feed/", "economic", "Sydney Agricultural Markets", -33.8688, 151.2093, "agricultural-commodities", "commodities", ["wheat", "barley", "canola", "pulses", "grain-prices", "harvest", "exports"], ["earth.usda-nass-news", "earth.freightwaves-logistics-news", "earth.worldbank-exports-gdp"], color="#eab308"),
    rss_news_source("earth.feedstuffs-livestock-news", "Feedstuffs Livestock News", "Feedstuffs coverage of animal agriculture, feed grains, livestock health, meat processing, input costs, exports, and protein supply-chain catalysts.", "https://www.feedstuffs.com/rss.xml", "economic", "Iowa Agricultural Markets", 41.5868, -93.625, "agricultural-commodities", "commodities", ["animal-agriculture", "feed-grains", "livestock-health", "meat-processing", "input-costs", "exports"], ["earth.usda-nass-news", "earth.beefcentral-livestock-news", "earth.graincentral-grain-news"], color="#65a30d"),
    rss_news_source("earth.producer-agriculture-news", "Western Producer Agriculture News", "Western Producer coverage of Canadian grain, oilseeds, livestock, farm policy, crop conditions, rail logistics, exports, and North American agricultural commodity markets.", "https://www.producer.com/feed/", "economic", "Saskatoon Agricultural Markets", 52.1579, -106.6702, "agricultural-commodities", "commodities", ["Canadian-grain", "oilseeds", "livestock", "farm-policy", "crop-conditions", "rail-logistics"], ["earth.usda-nass-news", "earth.graincentral-grain-news", "earth.freightwaves-logistics-news"], color="#16a34a"),
    rss_news_source("earth.economictimes-markets-news", "Economic Times Markets News", "Economic Times markets coverage of Indian equities, rates, currencies, commodities, earnings, IPOs, derivatives, and institutional trading catalysts.", "https://economictimes.indiatimes.com/markets/rssfeeds/1977021501.cms", "economic", "Mumbai Financial District", 19.076, 72.877, "india-markets", "equities", ["India", "equities", "rates", "currencies", "commodities", "IPOs", "derivatives"], ["earth.google-news-central-banks-rates", "earth.nikkei-business-news", "earth.investing-market-news"], color="#f97316"),
    rss_news_source("earth.moneycontrol-market-reports", "Moneycontrol Market Reports", "Moneycontrol market reports covering Indian equities, derivatives, commodities, currencies, institutional flows, corporate catalysts, and trading sentiment.", "https://www.moneycontrol.com/rss/marketreports.xml", "economic", "Mumbai Financial District", 19.076, 72.877, "india-markets", "multi-asset", ["India", "equities", "derivatives", "commodities", "currencies", "institutional-flows"], ["earth.google-news-central-banks-rates", "earth.nikkei-business-news", "earth.investing-market-news"], color="#dc2626"),
    rss_news_source("earth.moneycontrol-business-news", "Moneycontrol Business News", "Moneycontrol business coverage of Indian companies, policy, banking, infrastructure, consumption, technology, and sector-level equity catalysts.", "https://www.moneycontrol.com/rss/business.xml", "economic", "Mumbai Financial District", 19.076, 72.877, "india-markets", "equities", ["India", "business", "policy", "banking", "infrastructure", "consumption", "technology"], ["earth.google-news-central-banks-rates", "earth.nikkei-business-news", "earth.investing-market-news"], color="#dc2626"),
    rss_news_source("earth.business-standard-markets-news", "Business Standard Markets News", "Business Standard markets coverage of Indian equities, macro policy, banking, commodities, IPOs, currencies, earnings, and market structure.", "https://www.business-standard.com/rss/markets-106.rss", "economic", "Mumbai Financial District", 19.076, 72.877, "india-markets", "equities", ["India", "equities", "macro-policy", "banking", "commodities", "IPOs", "currencies"], ["earth.google-news-central-banks-rates", "earth.nikkei-business-news", "earth.investing-market-news"], color="#2563eb"),
    rss_news_source("earth.livemint-markets-news", "Mint Markets News", "Mint markets coverage of Indian equities, bonds, currencies, commodities, earnings, IPOs, derivatives, and cross-asset trading catalysts.", "https://www.livemint.com/rss/markets", "economic", "Mumbai Financial District", 19.076, 72.877, "india-markets", "multi-asset", ["India", "equities", "bonds", "currencies", "commodities", "earnings", "derivatives"], ["earth.google-news-central-banks-rates", "earth.nikkei-business-news", "earth.investing-market-news"], color="#059669"),
    rss_news_source("earth.livemint-economy-news", "Mint Economy News", "Mint economy coverage of Indian growth, inflation, fiscal policy, monetary policy, trade, consumption, infrastructure, and macro-financial transmission.", "https://www.livemint.com/rss/economy", "economic", "Mumbai Financial District", 19.076, 72.877, "india-macro", "macro-political-risk", ["India", "growth", "inflation", "fiscal-policy", "monetary-policy", "trade", "consumption"], ["earth.google-news-central-banks-rates", "earth.nikkei-business-news", "earth.investing-market-news"], color="#059669"),
    rss_news_source("earth.timesofindia-business-news", "Times of India Business News", "Times of India business coverage of Indian corporate activity, macro policy, consumption, infrastructure, banking, technology, and market-sensitive developments.", "https://timesofindia.indiatimes.com/rssfeeds/1898055.cms", "economic", "Mumbai Financial District", 19.076, 72.877, "india-markets", "equities", ["India", "corporate", "macro-policy", "consumption", "infrastructure", "banking", "technology"], ["earth.google-news-central-banks-rates", "earth.nikkei-business-news", "earth.investing-market-news"], color="#f59e0b"),
    rss_news_source("earth.hindubusinessline-markets-news", "Hindu BusinessLine Markets News", "Hindu BusinessLine markets coverage of Indian equities, commodities, agriculture, currencies, rates, corporate earnings, policy, and trading catalysts.", "https://www.thehindubusinessline.com/markets/feeder/default.rss", "economic", "Mumbai Financial District", 19.076, 72.877, "india-markets", "multi-asset", ["India", "equities", "commodities", "agriculture", "currencies", "rates", "earnings"], ["earth.google-news-central-banks-rates", "earth.nikkei-business-news", "earth.investing-market-news"], color="#7c3aed"),
    rss_news_source("earth.infomoney-brazil-markets", "InfoMoney Brazil Markets News", "InfoMoney coverage of Brazilian equities, rates, currencies, commodities, corporate earnings, fiscal policy, and investor positioning.", "https://www.infomoney.com.br/feed/", "economic", "São Paulo Financial District", -23.5505, -46.6333, "latam-markets", "multi-asset", ["Brazil", "equities", "rates", "currencies", "commodities", "earnings", "fiscal-policy"], ["earth.google-news-central-banks-rates", "earth.investing-market-news", "earth.worldbank-gdp-growth"], color="#22c55e"),
    rss_news_source("earth.moneytimes-brazil-markets", "Money Times Brazil Markets News", "Money Times coverage of Brazilian markets, companies, crypto, commodities, consumption, fiscal risk, and trading catalysts.", "https://www.moneytimes.com.br/feed/", "economic", "São Paulo Financial District", -23.5505, -46.6333, "latam-markets", "multi-asset", ["Brazil", "markets", "companies", "crypto", "commodities", "consumption", "fiscal-risk"], ["earth.google-news-central-banks-rates", "earth.investing-market-news", "earth.worldbank-gdp-growth"], color="#16a34a"),
    rss_news_source("earth.suno-brazil-investment-news", "Suno Brazil Investment News", "Suno coverage of Brazilian equities, dividends, listed companies, funds, macro policy, interest rates, and investor positioning.", "https://www.suno.com.br/feed/", "economic", "São Paulo Financial District", -23.5505, -46.6333, "latam-markets", "multi-asset", ["Brazil", "equities", "dividends", "funds", "macro-policy", "interest-rates"], ["earth.google-news-central-banks-rates", "earth.investing-market-news", "earth.worldbank-gdp-growth"], color="#84cc16"),
    rss_news_source("earth.elfinanciero-mexico-markets", "El Financiero Mexico Markets News", "El Financiero coverage of Mexican markets, banking, peso rates, corporate activity, energy, trade, fiscal policy, and North American supply chains.", "https://www.elfinanciero.com.mx/arc/outboundfeeds/rss/category/economia?outputType=xml", "economic", "Mexico City Financial District", 19.4326, -99.1332, "latam-markets", "multi-asset", ["Mexico", "markets", "banking", "peso", "corporate", "energy", "trade", "supply-chain"], ["earth.google-news-central-banks-rates", "earth.investing-market-news", "earth.worldbank-gdp-growth"], color="#dc2626"),
    rss_news_source("earth.ambito-argentina-markets", "Ambito Argentina Markets News", "Ambito coverage of Argentine markets, peso instability, inflation, rates, sovereign risk, commodities, agricultural exports, and political-economy catalysts.", "https://www.ambito.com/rss/pages/economia.xml", "economic", "Buenos Aires Financial District", -34.6037, -58.3816, "latam-markets", "multi-asset", ["Argentina", "peso", "inflation", "rates", "sovereign-risk", "commodities", "agricultural-exports"], ["earth.google-news-central-banks-rates", "earth.investing-market-news", "earth.worldbank-gdp-growth"], color="#38bdf8"),
    rss_news_source("earth.larepublica-colombia-business", "La República Colombia Business News", "La República coverage of Colombian business, finance, infrastructure, energy, trade, consumption, fiscal policy, and regional market catalysts.", "https://www.larepublica.co/rss/economia", "economic", "Bogotá Financial District", 4.711, -74.0721, "latam-markets", "multi-asset", ["Colombia", "business", "finance", "infrastructure", "energy", "trade", "fiscal-policy"], ["earth.google-news-central-banks-rates", "earth.investing-market-news", "earth.worldbank-gdp-growth"], color="#f59e0b"),
    rss_news_source("earth.businessday-nigeria-markets", "BusinessDay Nigeria Markets News", "BusinessDay Nigeria coverage of equities, banking, naira rates, energy, inflation, fiscal policy, agriculture, and West African market catalysts.", "https://businessday.ng/feed/", "economic", "Lagos Financial District", 6.5244, 3.3792, "africa-mena-markets", "multi-asset", ["Nigeria", "equities", "banking", "naira", "energy", "inflation", "agriculture"], ["earth.worldbank-gdp-growth", "earth.reliefweb-humanitarian-updates", "earth.investing-market-news"], color="#22c55e"),
    rss_news_source("earth.moneyweb-southafrica-markets", "Moneyweb South Africa Markets News", "Moneyweb coverage of South African equities, rand rates, banking, mining, energy, fiscal policy, listed companies, and investor positioning.", "https://www.moneyweb.co.za/feed/", "economic", "Johannesburg Financial District", -26.2041, 28.0473, "africa-mena-markets", "multi-asset", ["South-Africa", "equities", "rand", "banking", "mining", "energy", "fiscal-policy"], ["earth.worldbank-gdp-growth", "earth.reliefweb-humanitarian-updates", "earth.investing-market-news"], color="#f59e0b"),
    rss_news_source("earth.businessdailyafrica-markets", "Business Daily Africa Markets News", "Business Daily Africa coverage of East African equities, banking, currencies, infrastructure, trade, agriculture, energy, and regional corporate catalysts.", "https://www.businessdailyafrica.com/bd/rss.xml", "economic", "Nairobi Financial District", -1.2864, 36.8172, "africa-mena-markets", "multi-asset", ["East-Africa", "equities", "banking", "currencies", "infrastructure", "trade", "agriculture"], ["earth.worldbank-gdp-growth", "earth.reliefweb-humanitarian-updates", "earth.investing-market-news"], color="#059669"),
    rss_news_source("earth.myjoyonline-ghana-business", "JoyBusiness Ghana Business News", "JoyBusiness coverage of Ghanaian business, cedi rates, banking, cocoa, gold, energy, inflation, fiscal policy, and West African market catalysts.", "https://www.myjoyonline.com/business/rss", "economic", "Accra Financial District", 5.6037, -0.187, "africa-mena-markets", "multi-asset", ["Ghana", "business", "cedi", "banking", "cocoa", "gold", "energy", "inflation"], ["earth.worldbank-gdp-growth", "earth.reliefweb-humanitarian-updates", "earth.investing-market-news"], color="#eab308"),
    rss_news_source("earth.capitalethiopia-business", "Capital Ethiopia Business News", "Capital Ethiopia coverage of Ethiopian business, banking, foreign exchange, coffee, infrastructure, industrial policy, logistics, and frontier-market catalysts.", "https://capitalethiopia.com/feed/", "economic", "Addis Ababa Financial District", 9.03, 38.74, "africa-mena-markets", "frontier-markets", ["Ethiopia", "business", "banking", "foreign-exchange", "coffee", "infrastructure", "logistics"], ["earth.worldbank-gdp-growth", "earth.reliefweb-humanitarian-updates", "earth.investing-market-news"], color="#84cc16"),
    rss_news_source("earth.dailynewsegypt-business", "Daily News Egypt Business News", "Daily News Egypt coverage of Egyptian business, inflation, currency pressure, energy, infrastructure, tourism, agriculture, and macro-financial catalysts.", "https://www.dailynewsegypt.com/feed/", "economic", "Cairo Financial District", 30.0444, 31.2357, "africa-mena-markets", "multi-asset", ["Egypt", "business", "inflation", "currency-pressure", "energy", "infrastructure", "tourism"], ["earth.worldbank-gdp-growth", "earth.reliefweb-humanitarian-updates", "earth.investing-market-news"], color="#f97316"),
    rss_news_source("earth.theafricareport-business", "The Africa Report Business News", "The Africa Report coverage of African business, finance, commodities, infrastructure, politics, development finance, and cross-border investment catalysts.", "https://www.theafricareport.com/feed/", "economic", "Johannesburg Financial District", -26.2041, 28.0473, "africa-mena-markets", "frontier-markets", ["Africa", "business", "finance", "commodities", "infrastructure", "development-finance", "investment"], ["earth.worldbank-gdp-growth", "earth.reliefweb-humanitarian-updates", "earth.investing-market-news"], color="#10b981"),
    rss_news_source("earth.middleeastmonitor-geopolitics", "Middle East Monitor Geopolitics News", "Middle East Monitor coverage of regional conflict, diplomacy, sanctions, energy security, shipping risk, political instability, and geopolitical market catalysts.", "https://www.middleeastmonitor.com/feed/", "intelligence", "Istanbul Regional Hub", 41.0082, 28.9784, "geopolitical-risk", "macro-political-risk", ["Middle-East", "conflict", "diplomacy", "sanctions", "energy-security", "shipping-risk", "political-instability"], ["earth.worldbank-gdp-growth", "earth.reliefweb-humanitarian-updates", "earth.investing-market-news"], color="#dc2626"),
    rss_news_source("earth.miningcom-global-news", "MINING.com Global Mining News", "MINING.com coverage of global mining companies, exploration, project development, permitting, metals markets, supply disruption, and critical-minerals catalysts.", "https://www.mining.com/feed/", "economic", "Toronto Mining Finance Hub", 43.6532, -79.3832, "mining-commodities", "commodities", ["mining", "metals", "exploration", "permitting", "supply-disruption", "critical-minerals"], ["earth.worldbank-exports-gdp", "earth.investing-commodities-news", "earth.oilprice-energy-news"], color="#f59e0b", headers={"User-Agent": "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/131 Safari/537.36"}),
    rss_news_source("earth.miningcom-battery-metals-news", "MINING.com Battery Metals News", "MINING.com battery-metals coverage of lithium, nickel, cobalt, graphite, manganese, rare earths, project supply, processing bottlenecks, and EV-chain catalysts.", "https://www.mining.com/category/battery-metals/feed/", "economic", "Toronto Mining Finance Hub", 43.6532, -79.3832, "mining-commodities", "commodities", ["battery-metals", "lithium", "nickel", "cobalt", "graphite", "rare-earths", "EV-supply-chain"], ["earth.worldbank-exports-gdp", "earth.investing-commodities-news", "earth.oilprice-energy-news"], color="#84cc16", headers={"User-Agent": "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/131 Safari/537.36"}),
    rss_news_source("earth.miningcom-energy-news", "MINING.com Energy Minerals News", "MINING.com energy-minerals coverage of uranium, coal, oil sands, gas-linked mining, power fuels, permitting, production, and energy-security catalysts.", "https://www.mining.com/category/energy/feed/", "economic", "Toronto Mining Finance Hub", 43.6532, -79.3832, "mining-commodities", "commodities", ["uranium", "coal", "oil-sands", "power-fuels", "permitting", "energy-security"], ["earth.worldbank-exports-gdp", "earth.investing-commodities-news", "earth.oilprice-energy-news"], color="#f97316", headers={"User-Agent": "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/131 Safari/537.36"}),
    rss_news_source("earth.miningcom-markets-news", "MINING.com Metals Markets News", "MINING.com markets coverage of copper, gold, silver, iron ore, battery metals, mining equities, commodity positioning, price shocks, and supply-demand catalysts.", "https://www.mining.com/category/markets/feed/", "economic", "Toronto Mining Finance Hub", 43.6532, -79.3832, "mining-commodities", "commodities", ["copper", "gold", "silver", "iron-ore", "battery-metals", "mining-equities", "commodity-positioning"], ["earth.worldbank-exports-gdp", "earth.investing-commodities-news", "earth.oilprice-energy-news"], color="#dc2626", headers={"User-Agent": "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/131 Safari/537.36"}),
    rss_news_source("earth.expansion-spain-markets", "Expansión Spain Markets News", "Expansión coverage of Spanish and European markets, banking, energy, corporate earnings, real estate, regulation, and Iberian trading catalysts.", "https://e00-expansion.uecdn.es/rss/portada.xml", "economic", "Madrid Financial District", 40.4168, -3.7038, "europe-markets", "multi-asset", ["Spain", "Europe", "markets", "banking", "energy", "earnings", "real-estate"], ["earth.ft-alphaville-markets", "earth.economist-finance-economics", "earth.investing-market-news"], color="#f97316"),
    rss_news_source("earth.ilsole24ore-economy-news", "Il Sole 24 Ore Economy News", "Il Sole 24 Ore coverage of Italian and European economics, finance, banking, industrial policy, taxation, regulation, and market catalysts.", "https://www.ilsole24ore.com/rss/economia.xml", "economic", "Milan Financial District", 45.4642, 9.19, "europe-markets", "multi-asset", ["Italy", "Europe", "economics", "finance", "banking", "industrial-policy", "taxation"], ["earth.ft-alphaville-markets", "earth.economist-finance-economics", "earth.investing-market-news"], color="#2563eb"),
    rss_news_source("earth.euobserver-europe-policy", "EUobserver Europe Policy News", "EUobserver coverage of European Union policy, regulation, fiscal coordination, sanctions, energy security, migration, competition, and macro-political catalysts.", "https://euobserver.com/rss", "intelligence", "Brussels EU District", 50.8503, 4.3517, "europe-markets", "multi-asset", ["EU", "policy", "regulation", "fiscal-coordination", "sanctions", "energy-security", "competition"], ["earth.ft-alphaville-markets", "earth.economist-finance-economics", "earth.investing-market-news"], color="#dc2626"),
    rss_news_source("earth.cityam-uk-markets", "City A.M. UK Markets News", "City A.M. coverage of London markets, banking, fintech, equities, rates, real estate, transport, regulation, and UK corporate catalysts.", "https://www.cityam.com/feed/", "economic", "London Financial District", 51.5136, -0.098, "europe-markets", "multi-asset", ["UK", "London", "markets", "banking", "fintech", "equities", "rates", "real-estate"], ["earth.ft-alphaville-markets", "earth.economist-finance-economics", "earth.investing-market-news"], color="#7c3aed"),
    rss_news_source("earth.independent-ireland-business", "Irish Independent Business News", "Irish Independent business coverage of Irish and European companies, finance, technology, agriculture, property, taxation, and market-sensitive policy.", "https://www.independent.ie/business/rss/", "economic", "Dublin Financial District", 53.3498, -6.2603, "europe-markets", "multi-asset", ["Ireland", "Europe", "companies", "finance", "technology", "agriculture", "property", "taxation"], ["earth.ft-alphaville-markets", "earth.economist-finance-economics", "earth.investing-market-news"], color="#059669"),
    rss_news_source("earth.trends-belgium-business", "Trends Belgium Business News", "Trends coverage of Belgian and European business, finance, industrial policy, energy, logistics, technology, and corporate market catalysts.", "https://www.trends.be/feed/", "economic", "Brussels EU District", 50.8503, 4.3517, "europe-markets", "multi-asset", ["Belgium", "Europe", "business", "finance", "industrial-policy", "energy", "logistics", "technology"], ["earth.ft-alphaville-markets", "earth.economist-finance-economics", "earth.investing-market-news"], color="#f59e0b"),
    rss_news_source("earth.economist-europe-news", "Economist Europe News", "Economist Europe analysis of regional politics, security, fiscal policy, migration, energy, industrial competitiveness, and macro-financial transmission.", "https://www.economist.com/europe/rss.xml", "intelligence", "London Financial District", 51.5136, -0.098, "europe-markets", "multi-asset", ["Europe", "politics", "security", "fiscal-policy", "migration", "energy", "industrial-competitiveness"], ["earth.ft-alphaville-markets", "earth.economist-finance-economics", "earth.investing-market-news"], color="#dc2626"),
    rss_news_source("earth.cna-singapore-business", "CNA Singapore Business News", "Channel NewsAsia business coverage of Singapore and Southeast Asian markets, banking, technology, property, trade, energy, and regional corporate catalysts.", "https://www.channelnewsasia.com/api/v1/rss-outbound-feed?_format=xml&category=6511", "economic", "Singapore Financial District", 1.3521, 103.8198, "southeast-asia-markets", "multi-asset", ["Singapore", "Southeast-Asia", "business", "banking", "technology", "property", "trade"], ["earth.scmp-business-news", "earth.nikkei-asia-news", "earth.investing-market-news"], color="#dc2626"),
    rss_news_source("earth.philstar-philippines-business", "Philstar Philippines Business News", "Philippine Star business coverage of Philippine markets, banking, consumption, infrastructure, energy, overseas remittances, and corporate catalysts.", "https://www.philstar.com/rss/business", "economic", "Manila Financial District", 14.5995, 120.9842, "southeast-asia-markets", "multi-asset", ["Philippines", "markets", "banking", "consumption", "infrastructure", "energy", "remittances"], ["earth.scmp-business-news", "earth.nikkei-asia-news", "earth.investing-market-news"], color="#2563eb"),
    rss_news_source("earth.bangkokpost-thailand-business", "Bangkok Post Thailand Business News", "Bangkok Post business coverage of Thai markets, tourism, banking, manufacturing, energy, exports, infrastructure, and regional trading catalysts.", "https://www.bangkokpost.com/rss/data/business.xml", "economic", "Bangkok Financial District", 13.7563, 100.5018, "southeast-asia-markets", "multi-asset", ["Thailand", "markets", "tourism", "banking", "manufacturing", "energy", "exports"], ["earth.scmp-business-news", "earth.nikkei-asia-news", "earth.investing-market-news"], color="#7c3aed"),
    rss_news_source("earth.vnexpress-vietnam-business", "VnExpress Vietnam Business News", "VnExpress business coverage of Vietnamese manufacturing, exports, foreign investment, banking, property, technology, infrastructure, and supply-chain catalysts.", "https://e.vnexpress.net/rss/business.rss", "economic", "Hanoi Financial District", 21.0278, 105.8342, "southeast-asia-markets", "multi-asset", ["Vietnam", "manufacturing", "exports", "foreign-investment", "banking", "property", "supply-chain"], ["earth.scmp-business-news", "earth.nikkei-asia-news", "earth.investing-market-news"], color="#dc2626"),
    rss_news_source("earth.fmt-malaysia-business", "Free Malaysia Today Business News", "Free Malaysia Today business coverage of Malaysian markets, ringgit, banking, energy, plantations, technology, infrastructure, and policy catalysts.", "https://www.freemalaysiatoday.com/category/business/feed", "economic", "Kuala Lumpur Financial District", 3.139, 101.6869, "southeast-asia-markets", "multi-asset", ["Malaysia", "markets", "ringgit", "banking", "energy", "plantations", "technology", "infrastructure"], ["earth.scmp-business-news", "earth.nikkei-asia-news", "earth.investing-market-news"], color="#f59e0b"),
    rss_news_source("earth.scmp-top-news", "SCMP Top News", "South China Morning Post top coverage of China, Hong Kong, Asia geopolitics, policy, security, trade, technology, and macro-sensitive regional developments.", "https://www.scmp.com/rss/91/feed", "intelligence", "Hong Kong financial center", 22.319, 114.169, "china-macro-news", "multi-asset", ["China", "Hong-Kong", "Asia", "geopolitics", "policy", "security", "trade", "technology"], ["earth.scmp-business-news", "earth.nikkei-asia-news", "earth.investing-market-news"], color="#ef4444"),
    rss_news_source("earth.scmp-china-economy-news", "SCMP China Economy News", "South China Morning Post China economy coverage of growth, trade, manufacturing, property, inflation, employment, industrial policy, and financial-system risk.", "https://www.scmp.com/rss/318421/feed", "economic", "Hong Kong financial center", 22.319, 114.169, "china-macro-news", "multi-asset", ["China", "economy", "growth", "trade", "manufacturing", "property", "inflation", "industrial-policy"], ["earth.scmp-business-news", "earth.nikkei-asia-news", "earth.investing-market-news"], color="#ef4444"),
    rss_news_source("earth.abc-australia-business", "ABC Australia Business News", "ABC business coverage of Australian markets, banking, energy, mining, housing, consumer demand, regulation, and macro-financial catalysts.", "https://www.abc.net.au/news/feed/51120/rss.xml", "economic", "Sydney Financial District", -33.8688, 151.2093, "oceania-markets", "multi-asset", ["Australia", "markets", "banking", "energy", "mining", "housing", "consumer-demand"], ["earth.rba-media-releases", "earth.nikkei-asia-news", "earth.worldbank-exports-gdp"], color="#2563eb"),
    rss_news_source("earth.smh-australia-business", "SMH Australia Business News", "Sydney Morning Herald business coverage of Australian equities, banking, retail, property, mining, energy, regulation, and corporate catalysts.", "https://www.smh.com.au/rss/business.xml", "economic", "Sydney Financial District", -33.8688, 151.2093, "oceania-markets", "multi-asset", ["Australia", "equities", "banking", "retail", "property", "mining", "energy", "regulation"], ["earth.rba-media-releases", "earth.nikkei-asia-news", "earth.worldbank-exports-gdp"], color="#7c3aed"),
    rss_news_source("earth.nzherald-business", "New Zealand Herald Business News", "New Zealand Herald business coverage of New Zealand markets, dairy, property, banking, tourism, energy, trade, and corporate catalysts.", "https://www.nzherald.co.nz/arc/outboundfeeds/rss/section/business/?outputType=xml", "economic", "Auckland Financial District", -36.8509, 174.7645, "oceania-markets", "multi-asset", ["New-Zealand", "markets", "dairy", "property", "banking", "tourism", "energy", "trade"], ["earth.rba-media-releases", "earth.nikkei-asia-news", "earth.worldbank-exports-gdp"], color="#059669"),
    rss_news_source("earth.rnz-newzealand-business", "RNZ New Zealand Business News", "Radio New Zealand business coverage of New Zealand macro policy, agriculture, housing, infrastructure, energy, trade, and market-sensitive developments.", "https://www.rnz.co.nz/rss/business.xml", "economic", "Wellington Financial District", -41.2865, 174.7762, "oceania-markets", "multi-asset", ["New-Zealand", "macro-policy", "agriculture", "housing", "infrastructure", "energy", "trade"], ["earth.rba-media-releases", "earth.nikkei-asia-news", "earth.worldbank-exports-gdp"], color="#dc2626"),
    rss_news_source("earth.smallcaps-australia-markets", "Small Caps Australia Markets News", "Small Caps coverage of Australian small-cap equities, mining exploration, battery metals, biotechnology, capital raises, and speculative market catalysts.", "https://smallcaps.com.au/feed/", "economic", "Sydney Financial District", -33.8688, 151.2093, "oceania-markets", "multi-asset", ["Australia", "small-caps", "equities", "mining-exploration", "battery-metals", "biotechnology", "capital-raises"], ["earth.rba-media-releases", "earth.nikkei-asia-news", "earth.worldbank-exports-gdp"], color="#f59e0b"),
    rss_news_source("earth.postcourier-png-business", "Post-Courier Papua New Guinea News", "Post-Courier coverage of Papua New Guinea business, mining, LNG, agriculture, infrastructure, politics, and frontier-market catalysts.", "https://www.postcourier.com.pg/feed/", "economic", "Port Moresby Commercial Center", -9.4438, 147.1803, "oceania-frontier-markets", "multi-asset", ["Papua-New-Guinea", "business", "mining", "LNG", "agriculture", "infrastructure", "frontier-markets"], ["earth.rba-media-releases", "earth.nikkei-asia-news", "earth.worldbank-exports-gdp"], color="#84cc16"),
    rss_news_source("earth.devpolicy-pacific-development", "DevPolicy Pacific Development News", "Development Policy Centre coverage of Pacific development finance, labor mobility, infrastructure, climate adaptation, aid flows, and regional macro-political risk.", "https://devpolicy.org/feed/", "intelligence", "Canberra Policy Center", -35.2809, 149.13, "pacific-development", "multi-asset", ["Pacific", "development-finance", "labor-mobility", "infrastructure", "climate-adaptation", "aid-flows"], ["earth.rba-media-releases", "earth.nikkei-asia-news", "earth.worldbank-exports-gdp"], color="#06b6d4"),
    rss_news_source("earth.cbc-canada-business", "CBC Canada Business News", "CBC business coverage of Canadian markets, banking, energy, housing, consumer demand, labor, trade, regulation, and macro-financial catalysts.", "https://www.cbc.ca/webfeed/rss/rss-business", "economic", "Toronto Financial District", 43.6532, -79.3832, "canada-markets", "multi-asset", ["Canada", "markets", "banking", "energy", "housing", "consumer-demand", "labor", "trade"], ["earth.bank-of-canada-press", "earth.producer-agriculture-news", "earth.investing-market-news"], color="#dc2626"),
    rss_news_source("earth.constructconnect-canada-construction", "ConstructConnect Canada Construction News", "Journal of Commerce coverage of Canadian construction, infrastructure, labor, procurement, industrial projects, housing, and construction-cost catalysts.", "https://canada.constructconnect.com/joc/feed", "economic", "Vancouver Commercial Center", 49.2827, -123.1207, "canada-markets", "multi-asset", ["Canada", "construction", "infrastructure", "labor", "procurement", "industrial-projects", "housing"], ["earth.bank-of-canada-press", "earth.producer-agriculture-news", "earth.investing-market-news"], color="#f59e0b"),
    rss_news_source("earth.canadianminingjournal-news", "Canadian Mining Journal News", "Canadian Mining Journal coverage of Canadian mining projects, critical minerals, exploration, mine operations, permitting, processing, and commodity supply catalysts.", "https://www.canadianminingjournal.com/feed/", "economic", "Toronto Mining Finance Hub", 43.6532, -79.3832, "canada-markets", "multi-asset", ["Canada", "mining", "critical-minerals", "exploration", "mine-operations", "permitting", "commodity-supply"], ["earth.bank-of-canada-press", "earth.producer-agriculture-news", "earth.investing-market-news"], color="#a16207"),
    rss_news_source("earth.canadianmanufacturing-industry", "Canadian Manufacturing Industry News", "Canadian Manufacturing coverage of industrial production, automation, supply chains, energy costs, labor, factory investment, and manufacturing-sector catalysts.", "https://www.canadianmanufacturing.com/feed/", "economic", "Toronto Financial District", 43.6532, -79.3832, "canada-markets", "multi-asset", ["Canada", "manufacturing", "industrial-production", "automation", "supply-chain", "energy-costs", "factory-investment"], ["earth.bank-of-canada-press", "earth.producer-agriculture-news", "earth.investing-market-news"], color="#2563eb"),
    rss_news_source("earth.biv-britishcolumbia-business", "Business in Vancouver News", "Business in Vancouver coverage of British Columbia companies, real estate, ports, energy, technology, film, forestry, trade, and regional market catalysts.", "https://biv.com/rss", "economic", "Vancouver Commercial Center", 49.2827, -123.1207, "canada-markets", "multi-asset", ["British-Columbia", "companies", "real-estate", "ports", "energy", "technology", "forestry", "trade"], ["earth.bank-of-canada-press", "earth.producer-agriculture-news", "earth.investing-market-news"], color="#059669"),
    rss_news_source("earth.northernminer-canada-mining", "Northern Miner Canada Mining News", "Northern Miner coverage of Canadian and global mining finance, exploration, gold, copper, critical minerals, capital raises, permitting, and resource-equity catalysts.", "https://www.northernminer.com/feed/", "economic", "Toronto Mining Finance Hub", 43.6532, -79.3832, "canada-markets", "multi-asset", ["Canada", "mining-finance", "exploration", "gold", "copper", "critical-minerals", "capital-raises"], ["earth.bank-of-canada-press", "earth.producer-agriculture-news", "earth.investing-market-news"], color="#eab308"),
    rss_news_source("earth.insurancebusiness-canada", "Insurance Business Canada News", "Insurance Business Canada coverage of insurance markets, climate loss, catastrophe exposure, rates, regulation, underwriting, and financial-risk transfer catalysts.", "https://www.insurancebusinessmag.com/ca/rss/", "intelligence", "Toronto Financial District", 43.6532, -79.3832, "canada-markets", "multi-asset", ["Canada", "insurance", "climate-loss", "catastrophe-exposure", "rates", "regulation", "underwriting"], ["earth.bank-of-canada-press", "earth.producer-agriculture-news", "earth.investing-market-news"], color="#7c3aed"),
    rss_news_source("earth.aviationweek-aerospace-news", "Aviation Week Aerospace News", "Aviation Week coverage of airlines, aircraft manufacturing, defense aerospace, supply chains, safety, space, and aviation-sector market catalysts.", "https://aviationweek.com/rss.xml", "aviation", "Washington DC Aviation Hub", 38.907, -77.037, "aerospace-logistics", "commodities", ["aviation", "airlines", "aircraft-manufacturing", "defense-aerospace", "supply-chain", "space"], ["earth.freightwaves-logistics-news", "earth.gcaptain-maritime-news", "earth.adsb-hongkong-cargo-traffic"], color="#2563eb"),
    rss_news_source("earth.flightglobal-aviation-news", "FlightGlobal Aviation News", "FlightGlobal coverage of airlines, aircraft orders, airports, aerospace manufacturing, safety, defense aviation, and global air-transport market catalysts.", "https://www.flightglobal.com/rss", "aviation", "London Heathrow", 51.47, -0.4543, "aerospace-logistics", "commodities", ["aviation", "airlines", "aircraft-orders", "airports", "aerospace-manufacturing", "air-transport"], ["earth.freightwaves-logistics-news", "earth.gcaptain-maritime-news", "earth.adsb-hongkong-cargo-traffic"], color="#0284c7"),
    rss_news_source("earth.aircargonews-cargo-news", "Air Cargo News", "Air Cargo News coverage of air freight rates, cargo capacity, airport logistics, ecommerce shipping, freighter operations, and time-critical supply-chain catalysts.", "https://www.aircargonews.net/feed/", "aviation", "London Heathrow", 51.47, -0.4543, "air-cargo-logistics", "commodities", ["air-freight", "cargo-capacity", "airport-logistics", "ecommerce-shipping", "freighters", "supply-chain"], ["earth.freightwaves-logistics-news", "earth.gcaptain-maritime-news", "earth.adsb-hongkong-cargo-traffic"], color="#7c3aed"),
    rss_news_source("earth.railwaygazette-rail-news", "Railway Gazette Rail News", "Railway Gazette coverage of rail infrastructure, freight rail, rolling stock, signaling, cross-border corridors, public investment, and logistics-capacity catalysts.", "https://www.railwaygazette.com/rss", "infrastructure", "London Rail Hub", 51.507, -0.1276, "rail-logistics", "commodities", ["rail", "freight-rail", "rolling-stock", "signaling", "cross-border-corridors", "logistics-capacity"], ["earth.freightwaves-logistics-news", "earth.gcaptain-maritime-news", "earth.adsb-hongkong-cargo-traffic"], color="#059669"),
    rss_news_source("earth.seatrade-maritime-news", "Seatrade Maritime News", "Seatrade Maritime coverage of shipping markets, ports, containers, tankers, dry bulk, maritime security, decarbonization, and ocean freight catalysts.", "https://www.seatrade-maritime.com/rss.xml", "maritime", "Singapore Port", 1.2644, 103.84, "maritime-logistics", "commodities", ["shipping", "ports", "containers", "tankers", "dry-bulk", "maritime-security", "ocean-freight"], ["earth.freightwaves-logistics-news", "earth.gcaptain-maritime-news", "earth.adsb-hongkong-cargo-traffic"], color="#06b6d4"),
    rss_news_source("earth.containernews-shipping", "Container News Shipping News", "Container News coverage of container shipping, port congestion, terminal capacity, liner schedules, freight rates, equipment shortages, and supply-chain disruption.", "https://container-news.com/feed/", "maritime", "Rotterdam Port", 51.9555, 4.4652, "container-logistics", "commodities", ["container-shipping", "port-congestion", "terminal-capacity", "liner-schedules", "freight-rates", "equipment-shortages"], ["earth.freightwaves-logistics-news", "earth.gcaptain-maritime-news", "earth.adsb-hongkong-cargo-traffic"], color="#0ea5e9"),
    rss_news_source("earth.logisticsmanager-supplychain", "Logistics Manager Supply Chain News", "Logistics Manager coverage of warehousing, distribution, freight forwarding, inventory strategy, transport costs, supply-chain technology, and logistics disruption.", "https://www.logisticsmanager.com/feed/", "infrastructure", "London Logistics Hub", 51.507, -0.1276, "supply-chain-logistics", "commodities", ["warehousing", "distribution", "freight-forwarding", "inventory-strategy", "transport-costs", "logistics-disruption"], ["earth.freightwaves-logistics-news", "earth.gcaptain-maritime-news", "earth.adsb-hongkong-cargo-traffic"], color="#f59e0b"),
    rss_news_source("earth.supplychaindive-logistics", "Supply Chain Dive Logistics News", "Supply Chain Dive coverage of freight, procurement, manufacturing supply chains, inventory, tariffs, logistics technology, retail distribution, and disruption risk.", "https://www.supplychaindive.com/feeds/news/", "infrastructure", "Washington DC Logistics Hub", 38.907, -77.037, "supply-chain-logistics", "commodities", ["freight", "procurement", "manufacturing-supply-chain", "inventory", "tariffs", "retail-distribution", "disruption-risk"], ["earth.freightwaves-logistics-news", "earth.gcaptain-maritime-news", "earth.adsb-hongkong-cargo-traffic"], color="#dc2626"),
    rss_news_source("earth.defensenews-global-defense", "Defense News Global Defense", "Defense News coverage of defense procurement, military conflict, weapons programs, defense-industrial production, alliances, and geopolitical market catalysts.", "https://www.defensenews.com/arc/outboundfeeds/rss/?outputType=xml", "intelligence", "Washington DC Defense Hub", 38.907, -77.037, "defense-security", "defense-geopolitical-risk", ["defense-procurement", "military-conflict", "weapons-programs", "defense-industrial-production", "alliances"], ["earth.middleeastmonitor-geopolitics", "earth.aviationweek-aerospace-news", "earth.reliefweb-humanitarian-updates"], color="#dc2626"),
    rss_news_source("earth.breakingdefense-defense-news", "Breaking Defense News", "Breaking Defense coverage of defense technology, Pentagon policy, procurement, weapons production, military modernization, and defense-contractor catalysts.", "https://breakingdefense.com/feed/", "intelligence", "Washington DC Defense Hub", 38.907, -77.037, "defense-security", "defense-geopolitical-risk", ["defense-technology", "Pentagon", "procurement", "weapons-production", "military-modernization", "defense-contractors"], ["earth.middleeastmonitor-geopolitics", "earth.aviationweek-aerospace-news", "earth.reliefweb-humanitarian-updates"], color="#f97316"),
    rss_news_source("earth.defenseone-security-news", "Defense One Security News", "Defense One coverage of national security, military operations, defense technology, cybersecurity, procurement, geopolitics, and security-policy catalysts.", "https://www.defenseone.com/rss/all/", "intelligence", "Washington DC Defense Hub", 38.907, -77.037, "defense-security", "defense-geopolitical-risk", ["national-security", "military-operations", "defense-technology", "cybersecurity", "procurement", "geopolitics"], ["earth.middleeastmonitor-geopolitics", "earth.aviationweek-aerospace-news", "earth.reliefweb-humanitarian-updates"], color="#7c3aed"),
    rss_news_source("earth.navalnews-naval-defense", "Naval News Naval Defense News", "Naval News coverage of naval procurement, shipbuilding, maritime security, fleet deployments, sea-lane conflict, shipyards, and maritime-defense catalysts.", "https://www.navalnews.com/feed/", "intelligence", "Singapore Maritime Security Hub", 1.2644, 103.84, "naval-security", "defense-geopolitical-risk", ["naval-procurement", "shipbuilding", "maritime-security", "fleet-deployments", "sea-lane-conflict", "shipyards"], ["earth.middleeastmonitor-geopolitics", "earth.aviationweek-aerospace-news", "earth.reliefweb-humanitarian-updates"], color="#0284c7"),
    rss_news_source("earth.spacenews-space-industry", "SpaceNews Space Industry News", "SpaceNews coverage of launch, satellites, defense space, space policy, orbital infrastructure, commercial space investment, and aerospace supply-chain catalysts.", "https://spacenews.com/feed/", "intelligence", "Washington DC Space Hub", 38.907, -77.037, "space-security", "defense-geopolitical-risk", ["launch", "satellites", "defense-space", "space-policy", "orbital-infrastructure", "commercial-space"], ["earth.middleeastmonitor-geopolitics", "earth.aviationweek-aerospace-news", "earth.reliefweb-humanitarian-updates"], color="#2563eb"),
    rss_news_source("earth.spaceflightnow-launch-news", "Spaceflight Now Launch News", "Spaceflight Now coverage of rocket launches, spacecraft missions, launch delays, space infrastructure, crewed flight, and aerospace operational catalysts.", "https://spaceflightnow.com/feed/", "intelligence", "Cape Canaveral Spaceport", 28.3922, -80.6077, "space-security", "defense-geopolitical-risk", ["rocket-launches", "spacecraft", "launch-delays", "space-infrastructure", "crewed-flight", "aerospace-operations"], ["earth.middleeastmonitor-geopolitics", "earth.aviationweek-aerospace-news", "earth.reliefweb-humanitarian-updates"], color="#06b6d4"),
    rss_news_source("earth.satellitetoday-space-economy", "Satellite Today Space Economy News", "Satellite Today coverage of satellite communications, Earth observation, orbital connectivity, defense space, commercial operators, spectrum, and space-economy catalysts.", "https://www.satellitetoday.com/feed/", "intelligence", "Washington DC Space Hub", 38.907, -77.037, "space-security", "defense-geopolitical-risk", ["satellite-communications", "earth-observation", "orbital-connectivity", "defense-space", "spectrum", "space-economy"], ["earth.middleeastmonitor-geopolitics", "earth.aviationweek-aerospace-news", "earth.reliefweb-humanitarian-updates"], color="#84cc16"),
    rss_news_source("earth.theverge-technology-news", "The Verge Technology News", "The Verge coverage of consumer technology, AI platforms, semiconductors, devices, regulation, platform competition, and technology-equity catalysts.", "https://www.theverge.com/rss/index.xml", "cyber", "New York Technology Hub", 40.7128, -74.006, "technology-equities", "equities", ["consumer-technology", "AI-platforms", "semiconductors", "devices", "regulation", "platform-competition"], ["earth.wsj-technology-news", "earth.defenseone-security-news", "earth.cnbc-investing-news"], color="#7c3aed"),
    rss_news_source("earth.arstechnica-technology-news", "Ars Technica Technology News", "Ars Technica coverage of AI, semiconductors, software, cybersecurity, science, infrastructure, regulation, and technology-sector catalysts.", "https://feeds.arstechnica.com/arstechnica/index", "cyber", "San Francisco Technology Hub", 37.7749, -122.4194, "technology-equities", "equities", ["AI", "semiconductors", "software", "cybersecurity", "science", "infrastructure", "regulation"], ["earth.wsj-technology-news", "earth.defenseone-security-news", "earth.cnbc-investing-news"], color="#f97316"),
    rss_news_source("earth.wired-business-technology", "Wired Business Technology News", "Wired business coverage of AI, platforms, cybersecurity, digital infrastructure, regulation, labor, and technology-market catalysts.", "https://www.wired.com/feed/category/business/latest/rss", "cyber", "San Francisco Technology Hub", 37.7749, -122.4194, "technology-equities", "equities", ["AI", "platforms", "cybersecurity", "digital-infrastructure", "regulation", "technology-markets"], ["earth.wsj-technology-news", "earth.defenseone-security-news", "earth.cnbc-investing-news"], color="#111827"),
    rss_news_source("earth.mittechreview-ai-news", "MIT Technology Review AI News", "MIT Technology Review coverage of AI, computing, biotechnology, energy technology, semiconductors, innovation policy, and technology commercialization catalysts.", "https://www.technologyreview.com/feed/", "cyber", "Cambridge Massachusetts Technology Hub", 42.3736, -71.1097, "technology-equities", "equities", ["AI", "computing", "biotechnology", "energy-technology", "semiconductors", "innovation-policy"], ["earth.wsj-technology-news", "earth.defenseone-security-news", "earth.cnbc-investing-news"], color="#dc2626"),
    rss_news_source("earth.zdnet-enterprise-tech", "ZDNet Enterprise Technology News", "ZDNet coverage of enterprise software, cloud, AI, cybersecurity, devices, IT infrastructure, and technology-equity catalysts.", "https://www.zdnet.com/news/rss.xml", "cyber", "New York Technology Hub", 40.7128, -74.006, "technology-equities", "equities", ["enterprise-software", "cloud", "AI", "cybersecurity", "devices", "IT-infrastructure"], ["earth.wsj-technology-news", "earth.defenseone-security-news", "earth.cnbc-investing-news"], color="#2563eb"),
    rss_news_source("earth.siliconangle-enterprise-tech", "SiliconANGLE Enterprise Technology News", "SiliconANGLE coverage of cloud infrastructure, AI, semiconductors, cybersecurity, enterprise software, startups, and technology-market catalysts.", "https://siliconangle.com/feed/", "cyber", "Palo Alto Technology Hub", 37.4419, -122.143, "technology-equities", "equities", ["cloud-infrastructure", "AI", "semiconductors", "cybersecurity", "enterprise-software", "startups"], ["earth.wsj-technology-news", "earth.defenseone-security-news", "earth.cnbc-investing-news"], color="#059669"),
    rss_news_source("earth.therecord-cyber-news", "The Record Cybersecurity News", "The Record coverage of cyberattacks, state-backed hacking, vulnerability exploitation, critical infrastructure risk, cyber policy, and corporate security catalysts.", "https://therecord.media/feed", "cyber", "Washington DC Cybersecurity Hub", 38.907, -77.037, "cybersecurity-risk", "equities", ["cyberattacks", "state-backed-hacking", "vulnerability-exploitation", "critical-infrastructure", "cyber-policy"], ["earth.wsj-technology-news", "earth.defenseone-security-news", "earth.cnbc-investing-news"], color="#dc2626"),
    rss_news_source("earth.darkreading-cyber-news", "Dark Reading Cybersecurity News", "Dark Reading coverage of enterprise cybersecurity, vulnerabilities, ransomware, cloud security, threat intelligence, regulation, and operational-risk catalysts.", "https://www.darkreading.com/rss.xml", "cyber", "New York Cybersecurity Hub", 40.7128, -74.006, "cybersecurity-risk", "equities", ["enterprise-cybersecurity", "vulnerabilities", "ransomware", "cloud-security", "threat-intelligence"], ["earth.wsj-technology-news", "earth.defenseone-security-news", "earth.cnbc-investing-news"], color="#7c3aed"),
    rss_news_source("earth.cyberscoop-cyber-policy", "CyberScoop Cyber Policy News", "CyberScoop coverage of government cybersecurity, state-backed hacking, critical infrastructure defense, cyber regulation, intelligence, and security-policy catalysts.", "https://cyberscoop.com/feed/", "cyber", "Washington DC Cybersecurity Hub", 38.907, -77.037, "cybersecurity-risk", "equities", ["government-cybersecurity", "state-backed-hacking", "critical-infrastructure-defense", "cyber-regulation", "intelligence"], ["earth.wsj-technology-news", "earth.defenseone-security-news", "earth.cnbc-investing-news"], color="#2563eb"),
    rss_news_source("earth.hackernews-cyber-threats", "The Hacker News Cyber Threats", "The Hacker News coverage of vulnerabilities, malware, ransomware, exploit chains, data breaches, enterprise exposure, and fast-moving cybersecurity catalysts.", "https://thehackernews.com/feeds/posts/default", "cyber", "Singapore Cybersecurity Hub", 1.3521, 103.8198, "cybersecurity-risk", "equities", ["vulnerabilities", "malware", "ransomware", "exploit-chains", "data-breaches", "enterprise-exposure"], ["earth.wsj-technology-news", "earth.defenseone-security-news", "earth.cnbc-investing-news"], color="#ef4444"),
    # Global outlets
    rss_news_source("earth.nyt-world-news", "New York Times World News", "New York Times world headlines geocoded from explicit place mentions for geopolitical and macro risk correlation.", "https://rss.nytimes.com/services/xml/rss/nyt/World.xml", "intelligence", "New York media center", 40.712, -74.006, "world-news", "macro-political-risk", ["world-news", "geopolitics", "United-States"], ["earth.gdelt-global-news-events", "earth.bbc-world-news"]),
    rss_news_source("earth.nyt-business-news", "New York Times Business News", "New York Times business, markets, technology, energy, labor, and trade headlines correlated with macro and market key levels.", "https://rss.nytimes.com/services/xml/rss/nyt/Business.xml", "economic", "New York financial center", 40.706, -74.011, "business-news", "multi-asset", ["business", "markets", "technology", "energy"], ["earth.google-news-world-markets", "earth.keylevels-sp500"]),
    rss_news_source("earth.washington-post-business", "Washington Post Business News", "Washington Post business and economic policy headlines correlated with US macro, policy, and market key levels.", "https://feeds.washingtonpost.com/rss/business", "economic", "Washington DC financial policy center", 38.895, -77.036, "business-news", "multi-asset", ["business", "policy", "markets", "United-States"], ["earth.federal-reserve-press", "earth.treasury-yield-curve"]),
    rss_news_source("earth.npr-world-news", "NPR World News", "NPR world headlines geocoded from explicit place mentions for geopolitical and humanitarian risk correlation.", "https://feeds.npr.org/1004/rss.xml", "intelligence", "Washington DC media center", 38.895, -77.036, "world-news", "macro-political-risk", ["world-news", "geopolitics", "humanitarian"], ["earth.gdelt-global-news-events", "earth.nyt-world-news"]),
    rss_news_source("earth.npr-business-news", "NPR Business News", "NPR business, labor, consumer, energy, and economic headlines for US macro context.", "https://feeds.npr.org/1006/rss.xml", "economic", "Washington DC media center", 38.895, -77.036, "business-news", "multi-asset", ["business", "labor", "consumers", "United-States"], ["earth.nyt-business-news", "earth.google-news-central-banks-rates"]),
    rss_news_source("earth.un-news", "United Nations World News", "United Nations global humanitarian, conflict, development, climate, and food-security news correlated with disaster and conflict layers.", "https://news.un.org/feed/subscribe/en/news/all/rss.xml", "intelligence", "United Nations New York", 40.749, -73.968, "world-news", "macro-political-risk", ["United-Nations", "humanitarian", "conflict", "food-security"], ["earth.gdacs-alerts", "earth.gdelt-global-news-events"]),
    rss_news_source("earth.reliefweb-humanitarian-updates", "ReliefWeb Humanitarian Updates", "ReliefWeb humanitarian disaster, conflict, food-security, displacement, and crisis-response updates for global risk, commodity, insurance, and logistics correlation.", "https://reliefweb.int/updates/rss.xml", "natural-disaster", "ReliefWeb Geneva humanitarian coordination", 46.204, 6.143, "humanitarian-risk", "macro-political-risk", ["humanitarian", "disaster-response", "food-security", "displacement", "conflict"], ["earth.gdacs-alerts", "earth.nasa-eonet-events", "earth.un-news"], color="#ef4444"),
    rss_news_source("earth.ifrc-disaster-response", "IFRC Disaster Response News", "International Federation of Red Cross and Red Crescent disaster-response, emergency-appeal, climate, health, and humanitarian operations news for catastrophe and logistics-risk correlation.", "https://www.ifrc.org/rss.xml", "natural-disaster", "IFRC Geneva humanitarian operations", 46.204, 6.143, "disaster-response", "macro-political-risk", ["IFRC", "Red-Cross", "disaster-response", "climate", "health"], ["earth.reliefweb-humanitarian-updates", "earth.gdacs-alerts", "earth.nasa-eonet-events"], color="#dc2626"),
    rss_news_source("earth.who-health-emergencies-news", "WHO Africa Health News", "World Health Organization Regional Office for Africa current health, outbreak-response, public-health, and humanitarian news correlated with healthcare markets, travel risk, and humanitarian operations.", "https://www.afro.who.int/rss/featured-news.xml", "economic", "WHO Regional Office for Africa Brazzaville", -4.263, 15.242, "global-health", "healthcare-equities", ["WHO", "Africa", "disease-outbreak", "public-health", "health-emergency"], ["earth.fda-medwatch", "earth.ema-official-news", "earth.reliefweb-humanitarian-updates"], color="#22c55e"),
    rss_news_source("earth.cdc-health-security-news", "CDC Health Security News", "US Centers for Disease Control and Prevention online-newsroom media, outbreak, travel-health, and public-health security updates for healthcare-market and travel-risk correlation.", "https://tools.cdc.gov/api/v2/resources/media/132608.rss", "economic", "CDC Atlanta", 33.749, -84.388, "health-security", "healthcare-equities", ["CDC", "outbreak", "public-health", "travel-health", "health-security"], ["earth.who-health-emergencies-news", "earth.fda-medwatch", "earth.keylevels-healthcare-xlv"], color="#22c55e"),
    exclude_terms(rss_news_source("earth.cdc-international-outbreaks", "CDC International Outbreaks", "CDC international outbreak intelligence covering Ebola, dengue, mpox, and other cross-border disease threats for healthcare markets, travel risk, and humanitarian logistics correlation.", "https://tools.cdc.gov/api/v2/resources/media/733939.rss", "economic", "CDC Atlanta", 33.749, -84.388, "health-security", "healthcare-equities", ["CDC", "international-outbreak", "Ebola", "dengue", "mpox"], ["earth.who-health-emergencies-news", "earth.cdc-health-security-news", "earth.reliefweb-humanitarian-updates"], color="#22c55e"), ["Dengue", "Coronavirus Disease 2019"]),
    exclude_terms(rss_news_source("earth.cdc-us-outbreaks", "CDC US Outbreaks", "CDC US outbreak investigations covering foodborne illness, infectious-disease clusters, product exposures, and consumer-health threats for healthcare and consumer-staples market correlation.", "https://tools.cdc.gov/api/v2/resources/media/285676.rss", "economic", "CDC Atlanta", 33.749, -84.388, "health-security", "healthcare-equities", ["CDC", "US-outbreak", "foodborne-illness", "infectious-disease", "recall"], ["earth.fda-recalls", "earth.fda-medwatch", "earth.cdc-health-security-news"], color="#22c55e"), ["Alfalfa Sprouts", "Coronavirus Disease 2019"]),
    rss_news_source("earth.euronews-world-news", "Euronews World News", "Euronews European and international headlines geocoded from explicit place mentions for macro and geopolitical risk correlation.", "https://www.euronews.com/rss?level=theme&name=news", "intelligence", "Lyon media center", 45.764, 4.835, "world-news", "macro-political-risk", ["Europe", "world-news", "geopolitics"], ["earth.bbc-world-news", "earth.ecb-press"]),
    # UK/Europe direct coverage
    rss_news_source("earth.sky-world-news", "Sky News World", "Sky News world headlines geocoded from explicit place mentions for geopolitical risk and cross-market correlation.", "https://feeds.skynews.com/feeds/rss/world.xml", "intelligence", "London media center", 51.507, -0.128, "world-news", "macro-political-risk", ["world-news", "geopolitics", "United-Kingdom"], ["earth.bbc-world-news", "earth.gdelt-global-news-events"]),
    rss_news_source("earth.sky-business-news", "Sky News Business", "Sky News UK and international business headlines correlated with sterling, energy, and macro layers.", "https://feeds.skynews.com/feeds/rss/business.xml", "economic", "London financial center", 51.507, -0.128, "business-news", "multi-asset", ["business", "markets", "energy", "United-Kingdom"], ["earth.bbc-business-news", "earth.bank-of-england-news"]),
    # Canada and Asia-Pacific regional coverage
    rss_news_source("earth.cbc-world-news", "CBC World News", "CBC world headlines geocoded from explicit place mentions, adding North American perspective to geopolitical and macro risk coverage.", "https://www.cbc.ca/webfeed/rss/rss-world", "intelligence", "Toronto media center", 43.653, -79.383, "world-news", "macro-political-risk", ["world-news", "Canada", "geopolitics"], ["earth.bank-of-canada-news", "earth.gdelt-global-news-events"]),
    rss_news_source("earth.cbc-business-news", "CBC Business News", "CBC business, energy, mining, labor, and trade headlines correlated with Canadian commodity and macro exposure.", "https://www.cbc.ca/webfeed/rss/rss-business", "economic", "Toronto financial center", 43.653, -79.383, "business-news", "multi-asset", ["business", "Canada", "energy", "mining"], ["earth.bank-of-canada-news", "earth.cftc-gold-positioning"]),
    rss_news_source("earth.abc-australia-world-news", "ABC Australia World News", "Australian Broadcasting Corporation world headlines geocoded from explicit place mentions for Asia-Pacific geopolitical risk coverage.", "https://www.abc.net.au/news/feed/104217382/rss.xml", "intelligence", "Sydney media center", -33.868, 151.209, "world-news", "macro-political-risk", ["world-news", "Asia-Pacific", "Australia"], ["earth.rba-media-releases", "earth.gdelt-global-news-events"]),
    rss_news_source("earth.abc-australia-business-news", "ABC Australia Business News", "Australian business, commodity, energy, labor, and trade headlines correlated with Asia-Pacific and bulk-commodity markets.", "https://www.abc.net.au/news/feed/51892/rss.xml", "economic", "Sydney financial center", -33.868, 151.209, "business-news", "multi-asset", ["business", "Australia", "commodities", "Asia-Pacific"], ["earth.rba-media-releases", "earth.cftc-copper-positioning"]),
    rss_news_source("earth.nhk-japan-news", "NHK Japan News", "NHK Japan headlines in Japanese with place-aware extraction where supported, adding direct Japan macro and geopolitical coverage.", "https://www.nhk.or.jp/rss/news/cat0.xml", "intelligence", "Tokyo media center", 35.676, 139.650, "world-news", "macro-political-risk", ["Japan", "Asia-Pacific", "geopolitics"], ["earth.keylevels-dollar-yen", "earth.gdelt-global-news-events"]),
    rss_news_source("earth.japan-times-news", "Japan Times News", "Japan Times national, world, and business headlines geocoded from explicit place mentions for Japan and Asia-Pacific macro coverage.", "https://www.japantimes.co.jp/feed/", "intelligence", "Tokyo media center", 35.676, 139.650, "world-news", "macro-political-risk", ["Japan", "Asia-Pacific", "business"], ["earth.keylevels-dollar-yen", "earth.nhk-japan-news"]),
    rss_news_source("earth.scmp-china-news", "South China Morning Post China News", "South China Morning Post China and Asia headlines geocoded from explicit place mentions for Chinese macro, trade, and geopolitical risk coverage.", "https://www.scmp.com/rss/4/feed", "intelligence", "Hong Kong media center", 22.319, 114.169, "world-news", "macro-political-risk", ["China", "Hong-Kong", "trade", "Asia-Pacific"], ["earth.google-news-asia-pacific-markets", "earth.keylevels-bitcoin"]),
    rss_news_source("earth.korea-herald-business-news", "Korea Herald Business News", "Korea Herald business, market, technology, trade, and macro headlines for South Korea and Asia-Pacific trading correlation.", "https://www.koreaherald.com/rss/kh_Business", "economic", "Seoul financial center", 37.566, 126.978, "korean-market-news", "asia-pacific-equities", ["South-Korea", "business", "markets", "technology", "trade"], ["earth.google-news-asia-pacific-markets", "earth.scmp-china-news"], color="#38bdf8"),
    rss_news_source("earth.korea-herald-world-news", "Korea Herald World News", "Korea Herald world and geopolitical headlines geocoded from explicit place mentions for Asia-Pacific macro risk correlation.", "https://www.koreaherald.com/rss/kh_World", "intelligence", "Seoul media center", 37.566, 126.978, "world-news", "macro-political-risk", ["South-Korea", "world-news", "geopolitics", "Asia-Pacific"], ["earth.gdelt-global-news-events", "earth.google-news-asia-pacific-markets"], color="#38bdf8"),
    rss_news_source("earth.asiae-stock-news", "Asia Economy Stock News", "Asia Economy Korean stock-market, listed-company, sector, and investor headlines for Korean equity and Asia-Pacific risk correlation.", "https://view.asiae.co.kr/rss/stock.htm", "economic", "Seoul financial center", 37.566, 126.978, "korean-equities-news", "asia-pacific-equities", ["South-Korea", "stocks", "equities", "listed-companies"], ["earth.korea-herald-business-news", "earth.google-news-asia-pacific-markets"], color="#38bdf8"),
    rss_news_source("earth.asiae-economy-news", "Asia Economy Macro News", "Asia Economy Korean macroeconomic, policy, property, household, and financial-system headlines for Korean rates and Asia-Pacific macro correlation.", "https://view.asiae.co.kr/rss/economy.htm", "economic", "Seoul financial center", 37.566, 126.978, "korean-macro-news", "asia-pacific-rates", ["South-Korea", "economy", "policy", "rates", "property"], ["earth.asiae-stock-news", "earth.google-news-asia-pacific-markets"], color="#38bdf8"),
    rss_news_source("earth.asiae-world-news", "Asia Economy World News", "Asia Economy international and geopolitical headlines geocoded from explicit place mentions for Korean and Asia-Pacific risk correlation.", "https://view.asiae.co.kr/rss/world.htm", "intelligence", "Seoul media center", 37.566, 126.978, "world-news", "macro-political-risk", ["South-Korea", "world-news", "geopolitics", "Asia-Pacific"], ["earth.korea-herald-world-news", "earth.gdelt-global-news-events"], color="#38bdf8"),
    rss_news_source("earth.hankyung-economy-news", "Hankyung Economy News", "Korea Economic Daily macroeconomic, policy, industrial, labor, property, and trade headlines for Korean market and Asia-Pacific macro correlation.", "https://www.hankyung.com/feed/economy", "economic", "Seoul financial center", 37.566, 126.978, "korean-macro-news", "asia-pacific-rates", ["South-Korea", "economy", "policy", "trade", "industry"], ["earth.asiae-economy-news", "earth.google-news-asia-pacific-markets"], color="#38bdf8"),
    rss_news_source("earth.hankyung-finance-news", "Hankyung Finance News", "Korea Economic Daily finance, banking, securities, insurance, and market headlines for Korean financial-sector and Asia-Pacific trading correlation.", "https://www.hankyung.com/feed/finance", "economic", "Seoul financial center", 37.566, 126.978, "korean-financial-news", "asia-pacific-equities", ["South-Korea", "finance", "banking", "securities", "markets"], ["earth.hankyung-economy-news", "earth.asiae-stock-news"], color="#38bdf8"),
    rss_news_source("earth.nikkei-asia-news", "Nikkei Asia News", "Nikkei Asia business, markets, technology, geopolitics, and regional macro headlines for Japan and Asia-Pacific trading correlation.", "https://asia.nikkei.com/rss/feed/nar", "economic", "Tokyo financial center", 35.676, 139.650, "asia-pacific-market-news", "asia-pacific-equities", ["Japan", "Asia-Pacific", "markets", "technology", "geopolitics"], ["earth.bank-of-japan-news", "earth.keylevels-dollar-yen", "earth.google-news-asia-pacific-markets"], color="#ef4444"),
    rss_news_source("earth.nikkei-business-news", "Nikkei Business News", "Nikkei Business Japanese corporate, technology, industrial, market, and management headlines for Japan equity and yen correlation.", "https://business.nikkei.com/rss/sns/nb.rdf", "economic", "Tokyo financial center", 35.676, 139.650, "japan-business-news", "japan-equities", ["Japan", "business", "corporates", "technology", "industry"], ["earth.nikkei-asia-news", "earth.keylevels-japan-ewj", "earth.keylevels-dollar-yen"], color="#ef4444"),
    rss_news_source("earth.fnnews-korea-news", "Financial News Korea", "Financial News Korea broad market, economic, policy, corporate, and financial headlines for South Korea trading and macro correlation.", "https://www.fnnews.com/rss/r20/fn_realnews_all.xml", "economic", "Seoul financial center", 37.566, 126.978, "korean-market-news", "asia-pacific-equities", ["South-Korea", "markets", "economy", "corporates", "policy"], ["earth.hankyung-finance-news", "earth.asiae-stock-news"], color="#38bdf8"),
    rss_news_source("earth.nbs-china-statistical-releases", "NBS China Statistical Releases", "China National Bureau of Statistics official releases covering industrial production, retail sales, fixed-asset investment, GDP, inflation, property, and macro data for China, commodity, and Asia-Pacific trading correlation.", "https://www.stats.gov.cn/english/PressRelease/rss.xml", "economic", "National Bureau of Statistics Beijing", 39.904, 116.407, "china-macro-statistics", "china-macro", ["China", "NBS", "GDP", "inflation", "industrial-production", "retail-sales", "property"], ["earth.scmp-china-news", "earth.google-news-asia-pacific-markets", "earth.cftc-copper-positioning"], color="#ef4444"),
    rss_news_source("earth.itworld-korea-technology-news", "ITWorld Korea Technology News", "ITWorld Korea enterprise-technology, semiconductor, artificial-intelligence, cybersecurity, software, cloud, and IT-industry headlines for Korean technology-equity correlation.", "https://www.itworld.co.kr/rss", "economic", "Seoul technology center", 37.566, 126.978, "korean-technology-news", "technology-equities", ["South-Korea", "technology", "semiconductors", "AI", "cybersecurity", "software"], ["earth.hankyung-finance-news", "earth.asiae-stock-news"], color="#38bdf8"),
    rss_news_source("earth.zdnet-korea-technology-news", "ZDNet Korea Technology News", "ZDNet Korea technology-industry, semiconductor, artificial-intelligence, platform, cybersecurity, and digital-policy headlines for Korean technology-equity and Asia-Pacific correlation.", "http://feeds.feedburner.com/zdkorea", "economic", "Seoul technology center", 37.566, 126.978, "korean-technology-news", "technology-equities", ["South-Korea", "technology", "semiconductors", "AI", "platforms", "cybersecurity"], ["earth.itworld-korea-technology-news", "earth.hankyung-finance-news"], color="#38bdf8"),
    rss_news_source("earth.etoday-korea-news", "eToday Korea Market News", "eToday Korea broad financial, market, corporate, policy, and economic headlines for South Korean trading and Asia-Pacific macro correlation.", "https://rss.etoday.co.kr/eto/etoday_news_all.xml", "economic", "Seoul financial center", 37.566, 126.978, "korean-market-news", "asia-pacific-equities", ["South-Korea", "markets", "finance", "corporates", "economy"], ["earth.fnnews-korea-news", "earth.hankyung-finance-news"], color="#38bdf8"),
    # India and South Asia coverage
    rss_news_source("earth.times-of-india-world-news", "Times of India World News", "Times of India world headlines geocoded from explicit place mentions for India and global geopolitical risk coverage.", "https://timesofindia.indiatimes.com/rssfeeds/296589292.cms", "intelligence", "Mumbai media center", 19.076, 72.877, "world-news", "macro-political-risk", ["India", "world-news", "geopolitics"], ["earth.google-news-asia-pacific-markets", "earth.gdelt-global-news-events"]),
    rss_news_source("earth.times-of-india-business-news", "Times of India Business News", "Times of India business, markets, energy, infrastructure, and trade headlines correlated with India and commodity-market exposure.", "https://timesofindia.indiatimes.com/rssfeeds/1898055.cms", "economic", "Mumbai financial center", 19.076, 72.877, "business-news", "multi-asset", ["India", "business", "markets", "energy"], ["earth.google-news-energy-commodities", "earth.hindu-business-news"]),
    rss_news_source("earth.hindu-international-news", "The Hindu International News", "The Hindu international headlines geocoded from explicit place mentions for South Asian and global geopolitical coverage.", "https://www.thehindu.com/news/international/feeder/default.rss", "intelligence", "Chennai media center", 13.083, 80.270, "world-news", "macro-political-risk", ["India", "world-news", "geopolitics"], ["earth.times-of-india-world-news", "earth.gdelt-global-news-events"]),
    rss_news_source("earth.hindu-business-news", "The Hindu Business News", "The Hindu business, infrastructure, agriculture, energy, and market headlines correlated with India and commodity exposure.", "https://www.thehindu.com/business/feeder/default.rss", "economic", "Chennai financial center", 13.083, 80.270, "business-news", "multi-asset", ["India", "business", "agriculture", "energy"], ["earth.times-of-india-business-news", "earth.cftc-wheat-positioning"]),
    # Direct market, commodity, freight, and shipping coverage
    rss_news_source("earth.bloomberg-markets-news", "Bloomberg Markets News", "Bloomberg public markets RSS headlines covering cross-asset market moves, macro catalysts, and trading-relevant company news.", "https://feeds.bloomberg.com/markets/news.rss", "economic", "New York financial center", 40.706, -74.011, "markets-news", "multi-asset", ["markets", "stocks", "bonds", "currencies"], ["earth.keylevels-sp500", "earth.treasury-yield-curve"], color="#facc15"),
    rss_news_source("earth.bloomberg-economics-news", "Bloomberg Economics News", "Bloomberg public economics RSS headlines covering inflation, labor, central banks, trade, and growth catalysts.", "https://feeds.bloomberg.com/economics/news.rss", "economic", "New York financial center", 40.706, -74.011, "macro-news", "multi-asset", ["economics", "inflation", "central-banks", "labor"], ["earth.federal-reserve-press", "earth.treasury-yield-curve"], color="#facc15"),
    rss_news_source("earth.ft-commodities-news", "Financial Times Commodities News", "Financial Times public commodities RSS headlines covering energy, metals, agriculture, trade, and commodity-market catalysts.", "https://www.ft.com/commodities?format=rss", "economic", "London financial center", 51.507, -0.128, "commodities-news", "commodity-complex", ["commodities", "energy", "metals", "agriculture"], ["earth.cftc-gold-positioning", "earth.cftc-wheat-positioning", "earth.google-news-energy-commodities"], color="#f97316"),
    rss_news_source("earth.oilprice-energy-news", "OilPrice Energy News", "OilPrice energy-market headlines covering crude, natural gas, power, OPEC, geopolitics, and energy-infrastructure catalysts.", "https://oilprice.com/rss/main", "economic", "New York energy media center", 40.706, -74.011, "energy", "energy-commodity", ["oil", "natural-gas", "OPEC", "energy"], ["earth.google-news-energy-commodities", "earth.digitraffic-ais-vessels", "earth.wri-power-plants"], color="#f97316"),
    rss_news_source("earth.freightwaves-logistics-news", "FreightWaves Logistics News", "FreightWaves freight, trucking, rail, ocean shipping, supply-chain, and logistics headlines correlated with physical trade disruption layers.", "https://www.freightwaves.com/feed", "infrastructure", "Chattanooga freight media center", 35.045, -85.309, "logistics", "freight-shipping", ["freight", "trucking", "rail", "shipping", "supply-chain"], ["earth.digitraffic-road-traffic-messages", "earth.digitraffic-ais-vessels", "earth.adsb-memphis-cargo-traffic"], color="#38bdf8"),
    rss_news_source("earth.gcaptain-maritime-news", "gCaptain Maritime News", "gCaptain maritime casualties, shipping markets, ports, offshore energy, sanctions, and naval-logistics headlines.", "https://gcaptain.com/feed/", "infrastructure", "San Francisco maritime media center", 37.774, -122.419, "shipping", "freight-shipping", ["shipping", "ports", "maritime", "naval", "offshore"], ["earth.digitraffic-ais-vessels", "earth.hellenic-shipping-news", "earth.gdelt-global-news-events"], color="#38bdf8"),
    rss_news_source("earth.hellenic-shipping-news", "Hellenic Shipping News", "Hellenic Shipping News dry bulk, tanker, container, port, commodity, and maritime-market headlines for trading correlation.", "https://www.hellenicshippingnews.com/feed/", "infrastructure", "Piraeus shipping center", 37.941, 23.647, "shipping", "freight-shipping", ["shipping", "dry-bulk", "tankers", "containers", "ports"], ["earth.digitraffic-ais-vessels", "earth.cftc-wheat-positioning", "earth.oilprice-energy-news"], color="#38bdf8"),
    rss_news_source("earth.seekingalpha-market-currents", "Seeking Alpha Market Currents", "Seeking Alpha Market Currents headlines covering macro, commodities, earnings, rates, and market-moving corporate events.", "https://seekingalpha.com/market_currents.xml", "economic", "New York financial center", 40.706, -74.011, "markets-news", "multi-asset", ["markets", "earnings", "commodities", "macro"], ["earth.bloomberg-markets-news", "earth.keylevels-sp500"], color="#facc15"),
    rss_news_source("earth.coindesk-crypto-news", "CoinDesk Crypto News", "CoinDesk cryptocurrency, digital-asset market, regulation, exchange, and derivatives headlines correlated with perpetual positioning, liquidations, and spot liquidity.", "https://www.coindesk.com/arc/outboundfeeds/rss/", "economic", "New York crypto media center", 40.706, -74.011, "crypto-news", "crypto", ["crypto", "bitcoin", "ethereum", "derivatives", "regulation"], ["earth.edge-crypto-liquidations", "earth.edge-funding-arbitrage", "earth.bitget-futures-positioning"], color="#f59e0b"),
    rss_news_source("earth.cointelegraph-crypto-news", "Cointelegraph Crypto News", "Cointelegraph global crypto market, blockchain, regulation, exchange, and asset-specific headlines for trading correlation.", "https://cointelegraph.com/rss", "economic", "New York crypto media center", 40.706, -74.011, "crypto-news", "crypto", ["crypto", "bitcoin", "ethereum", "altcoins", "regulation"], ["earth.kucoin-futures-positioning", "earth.mexc-futures-positioning", "earth.edge-crypto-liquidations"], color="#f59e0b"),
    rss_news_source("earth.theblock-crypto-news", "The Block Crypto News", "The Block institutional digital-asset market, exchange, derivatives, regulation, and crypto-infrastructure headlines.", "https://www.theblock.co/rss.xml", "economic", "New York crypto media center", 40.706, -74.011, "crypto-news", "crypto", ["crypto", "markets", "exchanges", "derivatives", "regulation"], ["earth.bitget-futures-positioning", "earth.okx-crypto-swap-liquidity", "earth.edge-funding-arbitrage"], color="#f59e0b"),
    rss_news_source("earth.decrypt-crypto-news", "Decrypt Crypto News", "Decrypt crypto asset, policy, market-structure, and technology headlines correlated with digital-asset positioning and risk events.", "https://decrypt.co/feed", "economic", "New York crypto media center", 40.706, -74.011, "crypto-news", "crypto", ["crypto", "bitcoin", "ethereum", "policy", "markets"], ["earth.edge-crypto-liquidations", "earth.coinbase-spot-liquidity", "earth.sec-press-releases"], color="#f59e0b"),
    rss_news_source("earth.cryptoslate-crypto-news", "CryptoSlate Crypto News", "CryptoSlate crypto market, protocol, regulation, derivatives, and asset-specific headlines for cross-exchange correlation.", "https://cryptoslate.com/feed/", "economic", "Seattle crypto media center", 47.606, -122.332, "crypto-news", "crypto", ["crypto", "markets", "protocols", "derivatives", "regulation"], ["earth.gateio-futures-positioning", "earth.htx-futures-positioning", "earth.edge-funding-arbitrage"], color="#f59e0b"),
    rss_news_source("earth.utoday-crypto-news", "U.Today Crypto News", "U.Today crypto market, exchange, asset-specific, and regulation headlines correlated with live positioning and liquidation layers.", "https://u.today/rss", "economic", "London crypto media center", 51.507, -0.128, "crypto-news", "crypto", ["crypto", "bitcoin", "ethereum", "altcoins", "exchanges"], ["earth.edge-crypto-liquidations", "earth.bitfinex-spot-liquidity", "earth.bitstamp-spot-liquidity"], color="#f59e0b"),
    rss_news_source("earth.fdic-press-releases", "FDIC Banking Press Releases", "Federal Deposit Insurance Corporation press releases covering bank performance, deposit insurance, enforcement, resolutions, supervision, and US banking-system risk.", "https://public.govdelivery.com/topics/USFDIC_26/feed.rss", "economic", "FDIC Washington DC", 38.897, -77.029, "banking-regulation", "bank-equities", ["FDIC", "banking", "deposit-insurance", "bank-failures", "supervision"], ["earth.sec-press-releases", "earth.federal-reserve-press", "earth.options-financial-xlf"], color="#93c5fd"),
    rss_news_source("earth.cfpb-newsroom", "CFPB Consumer Finance News", "Consumer Financial Protection Bureau enforcement, rulemaking, supervision, consumer-credit, payments, and banking-policy announcements correlated with consumer-lender and bank equities.", "https://www.consumerfinance.gov/about-us/newsroom/feed/", "economic", "CFPB Washington DC", 38.897, -77.029, "consumer-finance-regulation", "bank-equities", ["CFPB", "consumer-credit", "payments", "banking", "enforcement"], ["earth.fdic-press-releases", "earth.sec-press-releases", "earth.options-financial-xlf"], color="#93c5fd"),
    rss_news_source("earth.occ-news-releases", "OCC Banking News Releases", "Office of the Comptroller of the Currency news releases covering national-bank supervision, enforcement, chartering, bank regulation, and financial-system policy.", "https://www2.occ.gov/rss/occ_news.xml", "economic", "OCC Washington DC", 38.897, -77.029, "banking-regulation", "bank-equities", ["OCC", "banking", "supervision", "enforcement", "national-banks"], ["earth.fdic-press-releases", "earth.federal-reserve-press", "earth.options-financial-xlf"], color="#93c5fd"),
    rss_news_source("earth.occ-bulletins", "OCC Supervisory Bulletins", "Office of the Comptroller of the Currency bulletins covering supervisory expectations, risk management, capital, compliance, technology, and bank operating requirements.", "https://www2.occ.gov/rss/occ_bulletins.xml", "economic", "OCC Washington DC", 38.897, -77.029, "banking-regulation", "bank-equities", ["OCC", "bulletins", "bank-supervision", "capital", "compliance"], ["earth.occ-news-releases", "earth.federal-reserve-press", "earth.options-financial-xlf"], color="#93c5fd"),
    rss_news_source("earth.occ-speeches", "OCC Speeches", "Office of the Comptroller of the Currency speeches covering banking supervision, financial inclusion, payments, digital assets, risk, and regulatory priorities.", "https://www2.occ.gov/rss/occ-speeches.xml", "economic", "OCC Washington DC", 38.897, -77.029, "banking-regulation", "bank-equities", ["OCC", "speeches", "banking", "payments", "digital-assets"], ["earth.occ-bulletins", "earth.sec-speeches-statements", "earth.options-financial-xlf"], color="#93c5fd"),
    rss_news_source("earth.occ-congressional-testimony", "OCC Congressional Testimony", "Office of the Comptroller of the Currency congressional testimony covering banking regulation, supervision, capital, financial stability, and national-bank policy.", "https://www2.occ.gov/rss/occ-congressional-testimony.xml", "economic", "OCC Washington DC", 38.897, -77.029, "banking-regulation", "bank-equities", ["OCC", "testimony", "Congress", "banking-regulation", "financial-stability"], ["earth.occ-news-releases", "earth.sec-congressional-testimony", "earth.options-financial-xlf"], color="#93c5fd"),
    rss_news_source("earth.finra-regulatory-notices", "FINRA Regulatory Notices", "FINRA regulatory, trade-reporting, election, and information notices covering broker-dealer obligations, market transparency, short-sale reporting, and equity microstructure rules.", "https://feeds.feedburner.com/FINRANotices", "economic", "FINRA Washington DC", 38.897, -77.029, "regulation", "equities", ["FINRA", "regulatory-notices", "market-structure", "broker-dealers"], ["earth.finra-official-news", "earth.finra-daily-short-volume", "earth.sec-press-releases"], color="#93c5fd"),
    rss_news_source("earth.finra-rule-filings", "FINRA Rule Filings", "FINRA rule filings covering proposed market-structure, broker-dealer, transparency, reporting, and trading-rule changes relevant to equity and options microstructure.", "https://feeds.feedburner.com/FINRARuleFilings", "economic", "FINRA Washington DC", 38.897, -77.029, "regulation", "equities", ["FINRA", "rule-filings", "market-structure", "trading-rules"], ["earth.finra-regulatory-notices", "earth.sec-press-releases", "earth.options-sp500-spy"], color="#93c5fd"),
    rss_news_source("earth.finra-official-news", "FINRA Official News", "FINRA regulatory, market-structure, broker-dealer, short-sale, transparency, and enforcement releases relevant to equity market microstructure.", "https://feeds.feedburner.com/FINRANews", "economic", "FINRA Washington DC", 38.897, -77.029, "regulation", "equities", ["FINRA", "market-structure", "short-selling", "broker-dealers", "enforcement"], ["earth.finra-daily-short-volume", "earth.sec-fails-to-deliver", "earth.sec-press-releases"], color="#93c5fd"),
    rss_news_source("earth.esma-official-news", "ESMA Official News", "European Securities and Markets Authority releases covering EU markets, derivatives, MiFID, clearing, disclosure, and financial-market regulation.", "https://www.esma.europa.eu/rss.xml", "economic", "ESMA Paris", 48.856, 2.352, "regulation", "multi-asset", ["ESMA", "Europe", "MiFID", "derivatives", "regulation"], ["earth.ecb-press", "earth.france24-business-news", "earth.keylevels-euro-usd"], color="#93c5fd"),
    rss_news_source("earth.nasdaq-markets-news", "Nasdaq Markets News", "Nasdaq market, equities, ETF, macro, and trading headlines correlated with index key levels, options positioning, and market microstructure.", "https://www.nasdaq.com/feed/rssoutbound?category=Markets", "economic", "Nasdaq New York", 40.756, -73.986, "markets-news", "equities", ["Nasdaq", "equities", "ETF", "markets", "trading"], ["earth.options-nasdaq-qqq", "earth.keylevels-nasdaq", "earth.finra-daily-short-volume"], color="#38bdf8"),
    nasdaq_trader_source("earth.nasdaq-current-headlines", "Nasdaq Trader Current Headlines", "Official Nasdaq Trader operational, market-data, connectivity, corporate-action, technical-alert, and market-notice headlines with alert metadata and equity/options microstructure correlations.", "https://www.nasdaqtrader.com/rss.aspx?feed=currentheadlines", "market-operations", ["Nasdaq", "market-operations", "technical-alerts", "corporate-actions", "market-data"], ["earth.nasdaq-trading-halts", "earth.options-nasdaq-qqq", "earth.keylevels-nasdaq", "earth.finra-daily-short-volume"]),
    nasdaq_trader_source("earth.nasdaq-trading-halts", "Nasdaq Trading Halts", "Official Nasdaq Trader equity trading-halt feed with issue symbols, halt/resumption times, reason codes, LULD pause threshold prices, key levels, MSA, and ticker correlations for equity and options trading.", "https://www.nasdaqtrader.com/rss.aspx?feed=tradehalts", "trading-halts", ["Nasdaq", "trading-halts", "LULD", "market-microstructure", "liquidity"], ["earth.nasdaq-current-headlines", "earth.finra-daily-short-volume", "earth.sec-fails-to-deliver", "earth.options-nasdaq-qqq"], max_entities=300, color="#fb7185"),
    rss_news_source("earth.finra-upc-advisories", "FINRA UPC Advisories", "FINRA UPC advisories covering unusual price, volume, corporate-action, and trading-integrity alerts relevant to equity microstructure, halts, and short-term trading risk.", "https://feeds.feedburner.com/FINRAUPCAdvisories", "economic", "FINRA Washington DC", 38.897, -77.029, "trading-advisories", "equities", ["FINRA", "UPC", "trading-advisories", "market-microstructure", "unusual-activity"], ["earth.nasdaq-trading-halts", "earth.finra-daily-short-volume", "earth.sec-fails-to-deliver"], color="#93c5fd"),
    rss_news_source("earth.thedefiant-defi-news", "The Defiant DeFi News", "The Defiant decentralized-finance, protocol, stablecoin, crypto-market, and infrastructure headlines correlated with exchange positioning and risk events.", "https://thedefiant.io/feed", "economic", "New York crypto media center", 40.706, -74.011, "crypto-news", "crypto", ["DeFi", "crypto", "stablecoins", "protocols", "markets"], ["earth.edge-crypto-liquidations", "earth.okx-crypto-swap-liquidity", "earth.gateio-futures-positioning"], color="#f59e0b"),
]


def fred_series_source(series, name, theme, asset_class, keywords, related_layers,
                       anchor_label="Federal Reserve Washington DC", latitude=38.895,
                       longitude=-77.036, color="#facc15"):
    url = f"https://fred.stlouisfed.org/graph/fredgraph.csv?id={series}"
    source = contextualize(
        manifest(
            f"earth.fred-{series.lower()}", name,
            f"Official FRED {series} series for {name.lower()} with latest observation, momentum, moving averages, rolling support/resistance key levels, MSA-style macro trend metadata, and trading-correlation keys.",
            "economic", url, "fred-series", 21600000, color, 1,
            headers={"user-agent": "curl/8.0 (compatible; WorldWideView data integration)"},
            homepage=f"https://fred.stlouisfed.org/series/{series}",
            license_name="FRED public graph data; series-specific source terms apply", cluster_enabled=True,
        ),
        anchor_label, latitude, longitude, theme, asset_class, keywords, related_layers,
    )
    if series.startswith(("MEDLISPRI","ACTLISCOU","MEDDAYONMAR","NEWLISCOU","PRIREDCOU","PRIINCCOU","PENLISCOU","MEDLISPRIPERSQUFEE")):
        source["x-wwv-source"]["sourceCredit"]="Realtor.com housing inventory data redistributed by FRED"
    return source

FRED_SERIES_SPECS = [
    ("DGS1MO", "FRED 1-Month Treasury Yield", "treasuries", "rates", ["Treasuries","interest-rates","yield-curve"], ["earth.treasury-yield-curve","earth.federal-reserve-press"]),
    ("DGS3MO", "FRED 3-Month Treasury Yield", "treasuries", "rates", ["Treasuries","interest-rates","yield-curve"], ["earth.treasury-yield-curve","earth.federal-reserve-press"]),
    ("DGS2", "FRED 2-Year Treasury Yield", "treasuries", "rates", ["Treasuries","interest-rates","yield-curve"], ["earth.treasury-yield-curve","earth.fred-t10y2y"]),
    ("DGS10", "FRED 10-Year Treasury Yield", "treasuries", "rates", ["Treasuries","interest-rates","yield-curve"], ["earth.treasury-yield-curve","earth.keylevels-us-10y"]),
    ("DGS30", "FRED 30-Year Treasury Yield", "treasuries", "rates", ["Treasuries","interest-rates","yield-curve"], ["earth.treasury-yield-curve","earth.keylevels-us-10y"]),
    ("T10Y2Y", "FRED 10Y-2Y Treasury Spread", "yield-curve", "rates", ["yield-curve","inversion","recession","interest-rates"], ["earth.treasury-yield-curve","earth.google-news-central-banks-rates"]),
    ("T10Y3M", "FRED 10Y-3M Treasury Spread", "yield-curve", "rates", ["yield-curve","inversion","recession","interest-rates"], ["earth.treasury-yield-curve","earth.google-news-central-banks-rates"]),
    ("SOFR", "FRED Secured Overnight Financing Rate", "money-markets", "rates", ["SOFR","funding","interest-rates"], ["earth.federal-reserve-press","earth.treasury-yield-curve"]),
    ("FEDFUNDS", "FRED Effective Federal Funds Rate", "money-markets", "rates", ["federal-funds","interest-rates","FOMC"], ["earth.federal-reserve-press","earth.fred-sofr"]),
    ("DFEDTARU", "FRED Fed Funds Target Upper Bound", "money-markets", "rates", ["federal-funds","FOMC","interest-rates"], ["earth.federal-reserve-press","earth.fred-fedfunds"]),
    ("DFEDTARL", "FRED Fed Funds Target Lower Bound", "money-markets", "rates", ["federal-funds","FOMC","interest-rates"], ["earth.federal-reserve-press","earth.fred-sofr"]),
    ("CPIAUCSL", "FRED US Consumer Price Index", "inflation", "macro", ["inflation","CPI","prices"], ["earth.federal-reserve-press","earth.bloomberg-economics-news"]),
    ("CPILFESL", "FRED US Core CPI", "inflation", "macro", ["inflation","core-CPI","prices"], ["earth.fred-cpiaucsl","earth.federal-reserve-press"]),
    ("PCEPI", "FRED US PCE Price Index", "inflation", "macro", ["inflation","PCE","prices"], ["earth.federal-reserve-press","earth.bloomberg-economics-news"]),
    ("PCEPILFE", "FRED US Core PCE Price Index", "inflation", "macro", ["inflation","core-PCE","prices"], ["earth.fred-pcepi","earth.federal-reserve-press"]),
    ("UNRATE", "FRED US Unemployment Rate", "labor", "macro", ["labor","unemployment","employment"], ["earth.fred-payems","earth.bloomberg-economics-news"]),
    ("PAYEMS", "FRED US Nonfarm Payrolls", "labor", "macro", ["labor","payrolls","employment"], ["earth.fred-unrate","earth.bloomberg-economics-news"]),
    ("ICSA", "FRED US Initial Jobless Claims", "labor", "macro", ["labor","jobless-claims","employment"], ["earth.fred-unrate","earth.keylevels-sp500"]),
    ("CCSA", "FRED US Continuing Jobless Claims", "labor", "macro", ["labor","jobless-claims","employment"], ["earth.fred-icsa","earth.fred-unrate"]),
    ("JTSJOL", "FRED US Job Openings", "labor", "macro", ["labor","job-openings","employment"], ["earth.fred-unrate","earth.bloomberg-economics-news"]),
    ("GDPC1", "FRED US Real GDP", "growth", "macro", ["GDP","growth","recession"], ["earth.bloomberg-economics-news","earth.keylevels-sp500"]),
    ("INDPRO", "FRED US Industrial Production", "growth", "macro", ["industrial-production","growth","manufacturing"], ["earth.freightwaves-logistics-news","earth.fred-gdpc1"]),
    ("RSAFS", "FRED US Retail and Food Services Sales", "consumption", "macro", ["retail-sales","consumption","growth"], ["earth.bloomberg-economics-news","earth.fred-gdpc1"]),
    ("UMCSENT", "FRED University of Michigan Consumer Sentiment", "consumption", "macro", ["consumer-sentiment","consumption","growth"], ["earth.fred-rsafs","earth.keylevels-sp500"]),
    ("HOUST", "FRED US Housing Starts", "housing", "macro", ["housing","construction","growth"], ["earth.fred-permit","earth.bloomberg-economics-news"]),
    ("PERMIT", "FRED US Building Permits", "housing", "macro", ["housing","construction","growth"], ["earth.fred-houst","earth.bloomberg-economics-news"]),
    ("NFCI", "FRED Chicago Fed Financial Conditions Index", "financial-conditions", "credit", ["financial-conditions","credit","liquidity"], ["earth.fred-bamlh0a0hym2","earth.keylevels-sp500"]),
    ("STLFSI4", "FRED St Louis Fed Financial Stress Index", "financial-conditions", "credit", ["financial-stress","credit","liquidity"], ["earth.fred-nfci","earth.keylevels-vix"]),
    ("BAMLH0A0HYM2", "FRED ICE BofA High-Yield Spread", "credit", "credit", ["high-yield","credit-spreads","risk-appetite"], ["earth.keylevels-sp500","earth.fred-vixcls"]),
    ("BAMLC0A0CM", "FRED ICE BofA Corporate Spread", "credit", "credit", ["investment-grade","credit-spreads","risk-appetite"], ["earth.fred-bamlh0a0hym2","earth.keylevels-sp500"]),
    ("VIXCLS", "FRED CBOE Volatility Index", "volatility", "equity-index", ["VIX","volatility","risk-appetite","options"], ["earth.keylevels-vix","earth.options-sp500-spy"]),
    ("DEXUSEU", "FRED US Dollar per Euro", "currencies", "fx", ["EURUSD","dollar","euro","FX"], ["earth.ecb-euro-fx-reference","earth.keylevels-euro-usd"], "European Central Bank Frankfurt", 50.110, 8.682),
    ("DEXJPUS", "FRED Japanese Yen per US Dollar", "currencies", "fx", ["USDJPY","dollar","yen","FX"], ["earth.keylevels-dollar-yen","earth.nhk-japan-news"], "Tokyo financial center", 35.676, 139.650),
    ("DEXCHUS", "FRED Chinese Yuan per US Dollar", "currencies", "fx", ["USDCNY","dollar","yuan","China","FX"], ["earth.scmp-china-news","earth.google-news-asia-pacific-markets"], "Hong Kong financial center", 22.319, 114.169),
    ("DEXBZUS", "FRED Brazilian Reais per US Dollar", "currencies", "fx", ["USDBRL","dollar","real","Brazil","FX"], ["earth.google-news-latin-america-commodities","earth.cftc-soybeans-positioning"], "Sao Paulo financial center", -23.550, -46.633),
    ("DEXMXUS", "FRED Mexican Pesos per US Dollar", "currencies", "fx", ["USDMXN","dollar","peso","Mexico","FX"], ["earth.google-news-latin-america-commodities","earth.fred-dtwexbgs"], "Mexico City financial center", 19.432, -99.133),
    ("DTWEXBGS", "FRED Nominal Broad US Dollar Index", "currencies", "fx", ["dollar-index","DXY","FX"], ["earth.fred-dexuseu","earth.fred-dexjpus"]),
    ("DCOILWTICO", "FRED WTI Crude Oil Price", "energy", "energy-commodity", ["oil","WTI","energy","commodities"], ["earth.keylevels-wti-crude","earth.oilprice-energy-news"], "New York Mercantile Exchange", 40.706, -74.011, "#f97316"),
    ("DCOILBRENTEU", "FRED Brent Crude Oil Price", "energy", "energy-commodity", ["oil","Brent","energy","commodities"], ["earth.keylevels-brent-crude","earth.oilprice-energy-news"], "London energy market", 51.507, -0.128, "#f97316"),
    ("DHHNGSP", "FRED Henry Hub Natural Gas Price", "energy", "energy-commodity", ["natural-gas","Henry-Hub","energy","commodities"], ["earth.keylevels-natural-gas","earth.oilprice-energy-news"], "Henry Hub Louisiana", 30.037, -91.887, "#f97316"),
    ("DGS1", "FRED 1-Year Treasury Yield", "treasuries", "rates", ['Treasuries', 'interest-rates', 'yield-curve'], ['earth.treasury-yield-curve', 'earth.fred-dgs2']),
    ("DGS3", "FRED 3-Year Treasury Yield", "treasuries", "rates", ['Treasuries', 'interest-rates', 'yield-curve'], ['earth.treasury-yield-curve', 'earth.fred-dgs2']),
    ("DGS5", "FRED 5-Year Treasury Yield", "treasuries", "rates", ['Treasuries', 'interest-rates', 'yield-curve'], ['earth.treasury-yield-curve', 'earth.fred-t5yie']),
    ("DGS7", "FRED 7-Year Treasury Yield", "treasuries", "rates", ['Treasuries', 'interest-rates', 'yield-curve'], ['earth.treasury-yield-curve', 'earth.fred-dgs10']),
    ("DGS20", "FRED 20-Year Treasury Yield", "treasuries", "rates", ['Treasuries', 'interest-rates', 'yield-curve'], ['earth.treasury-yield-curve', 'earth.fred-dgs30']),
    ("T5YIE", "FRED 5-Year Breakeven Inflation", "inflation-expectations", "rates", ['inflation-expectations', 'TIPS', 'breakevens'], ['earth.fred-cpiaucsl', 'earth.fred-dgs5']),
    ("T10YIE", "FRED 10-Year Breakeven Inflation", "inflation-expectations", "rates", ['inflation-expectations', 'TIPS', 'breakevens'], ['earth.fred-cpiaucsl', 'earth.fred-dgs10']),
    ("T5YIFR", "FRED 5-Year Forward Inflation Expectation", "inflation-expectations", "rates", ['inflation-expectations', 'TIPS', 'forward-rates'], ['earth.fred-t5yie', 'earth.fred-t10yie']),
    ("DFII10", "FRED 10-Year TIPS Real Yield", "real-rates", "rates", ['real-yields', 'TIPS', 'interest-rates'], ['earth.fred-dgs10', 'earth.fred-t10yie']),
    ("DFII5", "FRED 5-Year TIPS Real Yield", "real-rates", "rates", ['real-yields', 'TIPS', 'interest-rates'], ['earth.fred-dgs5', 'earth.fred-t5yie']),
    ("WALCL", "FRED Federal Reserve Balance Sheet", "central-bank-liquidity", "macro", ['Fed-balance-sheet', 'liquidity', 'QT'], ['earth.fred-wtregen', 'earth.fred-sofr']),
    ("RRPONTSYD", "FRED Overnight Reverse Repo Balance", "money-markets", "rates", ['reverse-repo', 'liquidity', 'money-markets'], ['earth.fred-sofr', 'earth.fred-walcl']),
    ("WTREGEN", "FRED Treasury General Account Balance", "money-markets", "rates", ['Treasury-General-Account', 'liquidity', 'fiscal'], ['earth.treasury-tga-cash-flows', 'earth.fred-walcl']),
    ("SOFR30DAYAVG", "FRED 30-Day Average SOFR", "money-markets", "rates", ['SOFR', 'funding', 'interest-rates'], ['earth.fred-sofr', 'earth.fred-sofr90dayavg']),
    ("SOFR90DAYAVG", "FRED 90-Day Average SOFR", "money-markets", "rates", ['SOFR', 'funding', 'interest-rates'], ['earth.fred-sofr', 'earth.fred-sofr30dayavg']),
    ("EFFR", "FRED Effective Federal Funds Rate Daily", "money-markets", "rates", ['federal-funds', 'funding', 'interest-rates'], ['earth.fred-fedfunds', 'earth.fred-sofr']),
    ("MORTGAGE30US", "FRED 30-Year Fixed Mortgage Rate", "housing", "credit", ['mortgage-rates', 'housing', 'interest-rates'], ['earth.fred-houst', 'earth.keylevels-us-10y']),
    ("CSUSHPINSA", "FRED Case-Shiller US Home Price Index", "housing", "macro", ['housing', 'home-prices', 'real-estate'], ['earth.fred-mortgage30us', 'earth.fred-mspus']),
    ("MSPUS", "FRED US Median New Home Price", "housing", "macro", ['housing', 'home-prices', 'construction'], ['earth.fred-csushpinsa', 'earth.fred-houst']),
    ("DGORDER", "FRED US Durable Goods Orders", "manufacturing", "macro", ['durable-goods', 'manufacturing', 'growth'], ['earth.fred-indpro', 'earth.fred-gdpc1']),
    ("CFNAI", "FRED Chicago Fed National Activity Index", "growth", "macro", ['growth', 'economic-activity', 'recession'], ['earth.fred-gdpc1', 'earth.fred-recprousm156n']),
    ("RECPROUSM156N", "FRED US Recession Probability", "growth", "macro", ['recession-probability', 'growth', 'macro-risk'], ['earth.fred-cfnai', 'earth.keylevels-sp500']),
    ("U6RATE", "FRED US U-6 Underemployment Rate", "labor", "macro", ['labor', 'underemployment', 'employment'], ['earth.fred-unrate', 'earth.fred-payems']),
    ("CIVPART", "FRED US Labor Force Participation Rate", "labor", "macro", ['labor-force', 'employment', 'participation'], ['earth.fred-unrate', 'earth.fred-payems']),
    ("ECIALLCIV", "FRED Employment Cost Index", "labor", "macro", ['employment-cost', 'wages', 'inflation'], ['earth.fred-ces0500000003', 'earth.fred-cpiaucsl']),
    ("PPIACO", "FRED Producer Price Index All Commodities", "inflation", "macro", ['PPI', 'producer-prices', 'inflation'], ['earth.fred-cpiaucsl', 'earth.fred-indpro']),
    ("PPIFIS", "FRED Producer Price Index Finished Goods", "inflation", "macro", ['PPI', 'producer-prices', 'inflation'], ['earth.fred-ppiaco', 'earth.fred-cpiaucsl']),
    ("SP500", "FRED S&P 500 Index", "equities", "equity-index", ['stocks', 'SP500', 'risk-appetite'], ['earth.keylevels-sp500', 'earth.options-sp500-spy']),
    ("PALLFNFINDEXM", "FRED Global All-Commodity Price Index", "commodities", "commodity-index", ['commodities', 'inflation', 'global-growth'], ['earth.keylevels-wti-crude', 'earth.keylevels-gold']),
    ("DEXKOUS", "FRED South Korean Won per US Dollar", "currencies", "fx", ['USDKRW', 'dollar', 'won', 'Korea'], ['earth.fred-dtwexbgs', 'earth.korea-herald-business-news'], "Seoul financial center", 37.566, 126.978),
    ("DEXCAUS", "FRED Canadian Dollar per US Dollar", "currencies", "fx", ['USDCAD', 'dollar', 'Canadian-dollar'], ['earth.fred-dtwexbgs', 'earth.cbc-canada-business'], "Toronto financial center", 43.653, -79.383),
    ("DEXSZUS", "FRED Swiss Franc per US Dollar", "currencies", "fx", ['USDCHF', 'dollar', 'Swiss-franc'], ['earth.fred-dtwexbgs', 'earth.snb-press-releases'], "Zurich financial center", 47.376, 8.541),
    ("DEXINUS", "FRED Indian Rupee per US Dollar", "currencies", "fx", ['USDINR', 'dollar', 'rupee', 'India'], ['earth.keylevels-usdinr', 'earth.timesofindia-business-news'], "Mumbai financial center", 19.076, 72.877),
    ("DEXNOUS", "FRED Norwegian Krone per US Dollar", "currencies", "fx", ['USDNOK', 'dollar', 'krone', 'Norway'], ['earth.fred-dtwexbgs', 'earth.norges-bank-press-releases'], "Oslo financial center", 59.913, 10.752),
    ("DEXSDUS", "FRED Swedish Krona per US Dollar", "currencies", "fx", ['USDSEK', 'dollar', 'krona', 'Sweden'], ['earth.fred-dtwexbgs', 'earth.riksbank-press-releases'], "Stockholm financial center", 59.329, 18.069),
    ("DEXDNUS", "FRED Danish Krone per US Dollar", "currencies", "fx", ['USDDKK', 'dollar', 'krone', 'Denmark'], ['earth.fred-dtwexbgs', 'earth.fred-dexuseu'], "Copenhagen financial center", 55.676, 12.568),
    ("DEXSFUS", "FRED South African Rand per US Dollar", "currencies", "fx", ['USDZAR', 'dollar', 'rand', 'South-Africa'], ['earth.fred-dtwexbgs', 'earth.moneyweb-southafrica-markets'], "Johannesburg financial center", -26.204, 28.047),
    ("DGS6MO", "FRED 6-Month Treasury Yield", "treasuries", "rates", ['Treasuries', 'interest-rates', 'yield-curve'], ['earth.treasury-yield-curve', 'earth.fred-dgs1']),
    ("POILWTIUSDM", "FRED IMF WTI Crude Oil Monthly Price", "energy", "energy-commodity", ['oil', 'WTI', 'inflation', 'commodities'], ['earth.keylevels-wti-crude', 'earth.nws-gulf-energy-weather'], "New York Mercantile Exchange", 40.706, -74.011, "#f97316"),
    ("POILBREUSDM", "FRED IMF Brent Crude Oil Monthly Price", "energy", "energy-commodity", ['oil', 'Brent', 'inflation', 'commodities'], ['earth.keylevels-brent-crude', 'earth.hormuz-daily-oil-exports'], "London energy market", 51.507, -0.128, "#f97316"),
    ("PNGASEUUSDM", "FRED IMF European Natural Gas Monthly Price", "energy", "energy-commodity", ['natural-gas', 'Europe', 'LNG', 'energy'], ['earth.keylevels-natural-gas', 'earth.metno-germany-power-weather'], "European gas market hub", 52.37, 4.9, "#60a5fa"),
    ("PNGASJPUSDM", "FRED IMF Japan LNG Import Monthly Price", "energy", "energy-commodity", ['LNG', 'Japan', 'natural-gas', 'imports'], ['earth.metno-japan-energy-weather', 'earth.inventory-japan-crude-jodi'], "Tokyo LNG import market", 35.676, 139.65, "#fb923c"),
    ("PCOPPUSDM", "FRED IMF Copper Monthly Price", "metals", "metals-commodity", ['copper', 'metals', 'electrification', 'China'], ['earth.keylevels-copper', 'earth.metno-chile-copper-weather'], "London Metal Exchange", 51.513, -0.09, "#fb923c"),
    ("PALUMUSDM", "FRED IMF Aluminum Monthly Price", "metals", "metals-commodity", ['aluminum', 'metals', 'manufacturing', 'energy'], ['earth.keylevels-copper', 'earth.metno-china-power-weather'], "London Metal Exchange", 51.513, -0.09, "#94a3b8"),
    ("PIORECRUSDM", "FRED IMF Iron Ore Monthly Price", "metals", "metals-commodity", ['iron-ore', 'steel', 'China', 'construction'], ['earth.miningcom-global-news', 'earth.metno-china-power-weather'], "Singapore iron ore market", 1.352, 103.82, "#78716c"),
    ("PMAIZMTUSDM", "FRED IMF Corn Monthly Price", "agriculture", "agricultural-commodity", ['corn', 'grains', 'food-inflation', 'biofuels'], ['earth.keylevels-corn', 'earth.nws-iowa-corn-weather'], "Chicago grain market", 41.878, -87.63, "#84cc16"),
    ("PWHEAMTUSDM", "FRED IMF Wheat Monthly Price", "agriculture", "agricultural-commodity", ['wheat', 'grains', 'food-inflation', 'exports'], ['earth.keylevels-wheat', 'earth.nws-kansas-wheat-weather'], "Chicago grain market", 41.878, -87.63, "#facc15"),
    ("PSOYBUSDQ", "FRED IMF Soybean Quarterly Price", "agriculture", "agricultural-commodity", ['soybeans', 'oilseeds', 'food-inflation', 'exports'], ['earth.keylevels-soybeans', 'earth.metno-brazil-soy-weather'], "Chicago grain market", 41.878, -87.63, "#84cc16"),
    ("PCOFFOTMUSDM", "FRED IMF Coffee Monthly Price", "agriculture", "agricultural-commodity", ['coffee', 'soft-commodities', 'food-inflation', 'Brazil'], ['earth.google-news-latin-america-commodities', 'earth.metno-brazil-soy-weather'], "New York soft commodities market", 40.706, -74.011, "#a16207"),
    ("PSUGAISAUSDM", "FRED IMF Sugar Monthly Price", "agriculture", "agricultural-commodity", ['sugar', 'soft-commodities', 'food-inflation', 'biofuels'], ['earth.metno-thailand-rice-weather', 'earth.google-news-latin-america-commodities'], "New York soft commodities market", 40.706, -74.011, "#f472b6"),
    ("PNICKUSDM", "FRED IMF Nickel Monthly Price", "metals", "metals-commodity", ['nickel', 'battery-metals', 'metals', 'EVs'], ['earth.miningcom-battery-metals-news', 'earth.options-copperminers-copx'], "London Metal Exchange", 51.513, -0.09, "#94a3b8"),
    ("PTINUSDM", "FRED IMF Tin Monthly Price", "metals", "metals-commodity", ['tin', 'metals', 'electronics', 'supply-chain'], ['earth.miningcom-global-news', 'earth.google-news-semiconductor-technology'], "London Metal Exchange", 51.513, -0.09, "#94a3b8"),
    ("PLEADUSDM", "FRED IMF Lead Monthly Price", "metals", "metals-commodity", ['lead', 'metals', 'batteries', 'mining'], ['earth.miningcom-global-news', 'earth.fred-pnickusdm'], "London Metal Exchange", 51.513, -0.09, "#94a3b8"),
    ("PZINCUSDM", "FRED IMF Zinc Monthly Price", "metals", "metals-commodity", ['zinc', 'metals', 'construction', 'mining'], ['earth.miningcom-global-news', 'earth.fred-pleadusdm'], "London Metal Exchange", 51.513, -0.09, "#94a3b8"),
    ("PURANUSDM", "FRED IMF Uranium Monthly Price", "energy", "energy-commodity", ['uranium', 'nuclear', 'energy-security', 'mining'], ['earth.keylevels-uranium-ura', 'earth.options-uranium-ura'], "Saskatoon uranium market", 52.133, -106.67, "#a3e635"),
    ("DRCCLACBS", "FRED Credit Card Loan Delinquency Rate", "credit", "credit", ['consumer-credit', 'delinquencies', 'banks', 'credit-risk'], ['earth.options-financial-xlf', 'earth.fred-tdsp']),
    ("DRALACBN", "FRED Business Loan Delinquency Rate", "credit", "credit", ['business-credit', 'delinquencies', 'banks', 'credit-risk'], ['earth.options-financial-xlf', 'earth.fred-bamlc0a0cm']),
    ("TDSP", "FRED Household Debt Service Ratio", "credit", "credit", ['household-debt', 'consumer-credit', 'credit-risk'], ['earth.fred-drcclacbs', 'earth.fred-rsafs']),
    ("DEXHKUS", "FRED Hong Kong Dollar per US Dollar", "currencies", "fx", ['USDHKD', 'dollar', 'Hong-Kong'], ['earth.fred-dtwexbgs', 'earth.hkma-press-releases'], "Hong Kong financial center", 22.319, 114.169),
    ("DEXSIUS", "FRED Singapore Dollar per US Dollar", "currencies", "fx", ['USDSGD', 'dollar', 'Singapore'], ['earth.fred-dtwexbgs', 'earth.google-news-asia-pacific-markets'], "Singapore financial center", 1.352, 103.82),
    ("DEXTAUS", "FRED Taiwan Dollar per US Dollar", "currencies", "fx", ['USDTWD', 'dollar', 'Taiwan', 'semiconductors'], ['earth.fred-dtwexbgs', 'earth.google-news-semiconductor-technology'], "Taipei financial center", 25.033, 121.565),
    ("DEXMAUS", "FRED Malaysian Ringgit per US Dollar", "currencies", "fx", ['USDMYR', 'dollar', 'Malaysia'], ['earth.fred-dtwexbgs', 'earth.fmt-malaysia-business'], "Kuala Lumpur financial center", 3.139, 101.687),
    ("DEXTHUS", "FRED Thai Baht per US Dollar", "currencies", "fx", ['USDTHB', 'dollar', 'Thailand'], ['earth.fred-dtwexbgs', 'earth.bangkokpost-thailand-business'], "Bangkok financial center", 13.756, 100.502),
    ("M2SL", "FRED US M2 Money Stock", "money-supply", "macro", ['M2', 'money-supply', 'liquidity'], ['earth.fred-walcl', 'earth.fred-m1sl']),
    ("M1SL", "FRED US M1 Money Stock", "money-supply", "macro", ['M1', 'money-supply', 'liquidity'], ['earth.fred-m2sl', 'earth.fred-walcl']),
    ("BOGMBASE", "FRED US Monetary Base", "money-supply", "macro", ['monetary-base', 'liquidity', 'Fed'], ['earth.fred-walcl', 'earth.fred-m2sl']),
    ("M2V", "FRED Velocity of M2 Money Stock", "money-supply", "macro", ['money-velocity', 'inflation', 'growth'], ['earth.fred-m2sl', 'earth.fred-cpiaucsl']),
    ("PSAVERT", "FRED US Personal Saving Rate", "consumption", "macro", ['savings', 'consumption', 'households'], ['earth.fred-rsafs', 'earth.fred-tdsp']),
    ("MICH", "FRED Michigan 1-Year Inflation Expectations", "inflation-expectations", "macro", ['inflation-expectations', 'consumer', 'Michigan'], ['earth.fred-t5yie', 'earth.fred-cpiaucsl']),
    ("EXPINF1YR", "FRED Cleveland Fed 1-Year Inflation Expectations", "inflation-expectations", "macro", ['inflation-expectations', 'Cleveland-Fed', 'rates'], ['earth.fred-mich', 'earth.fred-t10yie']),
    ("TOTBKCR", "FRED US Commercial Bank Credit", "bank-credit", "credit", ['bank-credit', 'lending', 'liquidity'], ['earth.fred-loans', 'earth.fred-walcl']),
    ("LOANS", "FRED US Bank Loans and Leases", "bank-credit", "credit", ['bank-loans', 'lending', 'credit'], ['earth.fred-totbkcr', 'earth.fred-dralacbn']),
    ("AAA", "FRED Moodys Aaa Corporate Bond Yield", "credit", "credit", ['corporate-bonds', 'credit', 'rates'], ['earth.fred-baa', 'earth.fred-bamlc0a0cm']),
    ("BAA", "FRED Moodys Baa Corporate Bond Yield", "credit", "credit", ['corporate-bonds', 'credit-spreads', 'rates'], ['earth.fred-aaa', 'earth.fred-bamlh0a0hym2']),
    ("AAA10Y", "FRED Aaa Corporate Bond Treasury Spread", "credit", "credit", ['corporate-spreads', 'credit', 'rates'], ['earth.fred-bamlc0a0cm', 'earth.fred-dgs10']),
    ("MORTGAGE15US", "FRED 15-Year Fixed Mortgage Rate", "housing", "credit", ['mortgage-rates', 'housing', 'interest-rates'], ['earth.fred-mortgage30us', 'earth.fred-houst']),
    ("RHORUSQ156N", "FRED US Homeownership Rate", "housing", "macro", ['housing', 'homeownership', 'real-estate'], ['earth.fred-csushpinsa', 'earth.fred-mortgage30us']),
    ("RRVRUSQ156N", "FRED US Rental Vacancy Rate", "housing", "macro", ['housing', 'rental-vacancy', 'real-estate'], ['earth.fred-rhorusq156n', 'earth.fred-mspus']),
    ("RSAHORUSQ156S", "FRED US Homeownership Rate Seasonally Adjusted", "housing", "macro", ['housing', 'homeownership', 'real-estate'], ['earth.fred-rhorusq156n', 'earth.fred-csushpinsa']),
    ("PRS85006092", "FRED US Nonfarm Business Unit Labor Costs", "labor", "macro", ['unit-labor-costs', 'productivity', 'inflation'], ['earth.fred-eciallciv', 'earth.fred-cpiaucsl']),
    ("CE16OV", "FRED US Employment Level", "labor", "macro", ['employment', 'labor', 'growth'], ['earth.fred-clf16ov', 'earth.fred-payems']),
    ("CLF16OV", "FRED US Civilian Labor Force Level", "labor", "macro", ['labor-force', 'employment', 'participation'], ['earth.fred-ce16ov', 'earth.fred-civpart']),
    ("WLEMUINDXD", "FRED World Uncertainty Index", "uncertainty", "macro-political-risk", ['uncertainty', 'geopolitics', 'risk-appetite'], ['earth.fred-gepucurrent', 'earth.gdelt-global-news-events']),
    ("GEPUCURRENT", "FRED Global Economic Policy Uncertainty", "uncertainty", "macro-political-risk", ['policy-uncertainty', 'geopolitics', 'risk-appetite'], ['earth.fred-wlemuindxd', 'earth.gdelt-global-news-events']),
    ("EMVTRADEPOLEMV", "FRED Trade Policy Equity Market Volatility", "uncertainty", "macro-political-risk", ['trade-policy', 'tariffs', 'volatility'], ['earth.fred-gepucurrent', 'earth.ustr-trade-releases']),
    ("EMVMACROBUS", "FRED Macroeconomic Business Equity Market Volatility", "uncertainty", "macro-political-risk", ['macro-uncertainty', 'business', 'volatility'], ['earth.fred-gepucurrent', 'earth.keylevels-sp500']),
    ("VXNCLS", "FRED Nasdaq 100 Volatility Index", "volatility", "equity-index", ['VXN', 'Nasdaq', 'volatility', 'options'], ['earth.keylevels-nasdaq', 'earth.options-nasdaq-qqq']),
    ("RVXCLS", "FRED Russell 2000 Volatility Index", "volatility", "equity-index", ['RVX', 'Russell', 'small-caps', 'volatility'], ['earth.options-russell-iwm', 'earth.keylevels-sp500']),
    ("OVXCLS", "FRED Crude Oil Volatility Index", "volatility", "energy-commodity", ['OVX', 'oil', 'volatility', 'options'], ['earth.keylevels-wti-crude', 'earth.options-crude-uso']),
    ("GVZCLS", "FRED Gold Volatility Index", "volatility", "metals-commodity", ['GVZ', 'gold', 'volatility', 'options'], ['earth.keylevels-gold', 'earth.options-gold-gld']),
    ("BAMLH0A0HYM2EY", "FRED ICE BofA High-Yield Effective Yield", "credit", "credit", ['high-yield', 'effective-yield', 'credit-risk'], ['earth.fred-bamlh0a0hym2', 'earth.options-highyield-hyg']),
    ("BAMLC0A0CMEY", "FRED ICE BofA Corporate Effective Yield", "credit", "credit", ['investment-grade', 'effective-yield', 'credit-risk'], ['earth.fred-bamlc0a0cm', 'earth.options-corporate-lqd']),
    ("BAMLC0A1CAAAEY", "FRED ICE BofA AAA Corporate Effective Yield", "credit", "credit", ['AAA', 'corporate-bonds', 'credit-risk'], ['earth.fred-aaa', 'earth.fred-bamlc0a0cmey']),
    ("BAMLC0A1CAAA", "FRED ICE BofA AAA Corporate Spread", "credit", "credit", ['AAA', 'corporate-spreads', 'credit-risk'], ['earth.fred-aaa10y', 'earth.fred-bamlc0a0cm']),
    ("BAMLC0A2CAA", "FRED ICE BofA AA Corporate Spread", "credit", "credit", ['AA', 'corporate-spreads', 'credit-risk'], ['earth.fred-bamlc0a1caaa', 'earth.fred-bamlc0a0cm']),
    ("BAMLC0A3CA", "FRED ICE BofA A Corporate Spread", "credit", "credit", ['A', 'corporate-spreads', 'credit-risk'], ['earth.fred-bamlc0a2caa', 'earth.fred-bamlc0a0cm']),
    ("NFCILEVERAGE", "FRED Financial Conditions Leverage Subindex", "financial-conditions", "credit", ['financial-conditions', 'leverage', 'credit'], ['earth.fred-nfci', 'earth.fred-bamlh0a0hym2']),
    ("NFCICREDIT", "FRED Financial Conditions Credit Subindex", "financial-conditions", "credit", ['financial-conditions', 'credit', 'liquidity'], ['earth.fred-nfci', 'earth.fred-totbkcr']),
    ("NFCIRISK", "FRED Financial Conditions Risk Subindex", "financial-conditions", "credit", ['financial-conditions', 'risk', 'volatility'], ['earth.fred-nfci', 'earth.keylevels-vix']),
    ("TCU", "FRED US Industrial Capacity Utilization", "manufacturing", "macro", ['capacity-utilization', 'manufacturing', 'growth'], ['earth.fred-indpro', 'earth.fred-dgorder']),
    ("OPHNFB", "FRED US Nonfarm Business Productivity", "labor", "macro", ['productivity', 'labor', 'growth'], ['earth.fred-prs85006092', 'earth.fred-gdpc1']),
    ("PRS85006173", "FRED US Nonfarm Business Output per Hour", "labor", "macro", ['productivity', 'output-per-hour', 'growth'], ['earth.fred-ophnfb', 'earth.fred-prs85006092']),
    ("PCECC96", "FRED US Real Personal Consumption Expenditures", "consumption", "macro", ['consumption', 'PCE', 'growth'], ['earth.fred-pcepi', 'earth.fred-rsafs']),
    ("PCEC96", "FRED US Real PCE Current Dollars", "consumption", "macro", ['consumption', 'PCE', 'growth'], ['earth.fred-pcecc96', 'earth.fred-dspic96']),
    ("DPIC96", "FRED US Real Disposable Personal Income", "consumption", "macro", ['income', 'consumption', 'households'], ['earth.fred-dspic96', 'earth.fred-psavert']),
    ("DSPIC96", "FRED US Disposable Personal Income", "consumption", "macro", ['income', 'consumption', 'households'], ['earth.fred-dpic96', 'earth.fred-rsafs']),
    ("RRSFS", "FRED US Advance Retail Sales ex Food Services", "consumption", "macro", ['retail-sales', 'consumption', 'growth'], ['earth.fred-rsafs', 'earth.fred-rsxfs']),
    ("RSXFS", "FRED US Retail Sales ex Motor Vehicles", "consumption", "macro", ['retail-sales', 'consumption', 'growth'], ['earth.fred-rrsfs', 'earth.fred-rsafs']),
    ("EXPGS", "FRED US Exports of Goods and Services", "trade", "macro", ['exports', 'trade', 'growth'], ['earth.fred-impgs', 'earth.fred-netexp']),
    ("IMPGS", "FRED US Imports of Goods and Services", "trade", "macro", ['imports', 'trade', 'growth'], ['earth.fred-expgs', 'earth.fred-netexp']),
    ("NETEXP", "FRED US Net Exports of Goods and Services", "trade", "macro", ['trade-deficit', 'exports', 'imports'], ['earth.fred-expgs', 'earth.fred-impgs']),
    ("IR14270", "FRED OECD US Consumer Confidence Indicator", "consumption", "macro", ['consumer-confidence', 'consumption', 'growth'], ['earth.fred-umcsent', 'earth.fred-rsafs']),
    ("IR3TIB01USM156N", "FRED US 3-Month Interbank Rate Monthly", "money-markets", "rates", ['interbank-rates', 'money-markets', 'interest-rates'], ['earth.fred-sofr', 'earth.fred-ir3tib01usq156n']),
    ("IR3TIB01USQ156N", "FRED US 3-Month Interbank Rate Quarterly", "money-markets", "rates", ['interbank-rates', 'money-markets', 'interest-rates'], ['earth.fred-ir3tib01usm156n', 'earth.fred-sofr']),
    ("GCE", "FRED US Government Consumption and Investment", "fiscal", "macro", ['government-spending', 'fiscal', 'growth'], ['earth.fred-fgexpnd', 'earth.fred-gdpc1']),
    ("FGEXPND", "FRED US Federal Government Expenditures", "fiscal", "macro", ['federal-spending', 'fiscal', 'growth'], ['earth.fred-gce', 'earth.fred-fgdef']),
    ("FGDEF", "FRED US Federal Government Deficit", "fiscal", "macro", ['federal-deficit', 'fiscal', 'debt'], ['earth.fred-fgexpnd', 'earth.fred-gfdebtn']),
    ("GFDEGDQ188S", "FRED Federal Debt to GDP", "fiscal", "macro", ['federal-debt', 'debt-to-GDP', 'fiscal-risk'], ['earth.fred-gfdebtn', 'earth.fred-gdpc1']),
    ("GFDEBTN", "FRED US Federal Debt Total", "fiscal", "macro", ['federal-debt', 'Treasuries', 'fiscal-risk'], ['earth.fred-gfdegdq188s', 'earth.treasury-debt-to-penny']),
    ("A019RE1Q156NBEA", "FRED Net Government Saving Share GDP", "fiscal", "macro", ['government-saving', 'fiscal', 'deficit'], ['earth.fred-fgdef', 'earth.fred-gfdegdq188s']),
    ("PERMIT1", "FRED 1-Unit Building Permits", "housing", "macro", ["building-permits", "single-family", "housing", "construction"], ["earth.fred-houst", "earth.fred-mortgage30us"]),
    ("PERMIT5", "FRED 5+ Unit Building Permits", "housing", "macro", ["building-permits", "multifamily", "housing", "construction"], ["earth.fred-permit1", "earth.fred-houst"]),
    ("HOUST1F", "FRED Single-Family Housing Starts", "housing", "macro", ["housing-starts", "single-family", "construction"], ["earth.fred-houst", "earth.fred-permit1"]),
    ("HOUST5F", "FRED Multifamily Housing Starts", "housing", "macro", ["housing-starts", "multifamily", "construction"], ["earth.fred-houst1f", "earth.fred-permit5"]),
    ("COMPUTSA", "FRED Housing Completions", "housing", "macro", ["housing-completions", "construction", "supply"], ["earth.fred-houst", "earth.fred-houst1f"]),
    ("HSN1F", "FRED New Single-Family Home Sales", "housing", "macro", ["new-home-sales", "housing", "construction"], ["earth.fred-computsa", "earth.fred-mspus"]),
    ("TOTALSL", "FRED Total Consumer Credit", "consumer-credit", "credit", ["consumer-credit", "household-credit", "credit-risk"], ["earth.fred-revolsl", "earth.fred-consumer"]),
    ("EMRATIO", "FRED US Employment Population Ratio", "labor", "macro", ["employment-population-ratio", "labor", "growth"], ["earth.fred-payems", "earth.fred-unrate"]),
    ("JTSLDL", "FRED JOLTS Layoffs and Discharges", "labor", "macro", ["JOLTS", "layoffs", "labor-market"], ["earth.fred-icsa", "earth.fred-unrate"]),
    ("CPIUFDSL", "FRED US Food CPI", "inflation", "macro", ["food-inflation", "CPI", "consumer-prices"], ["earth.fred-cpiaucsl", "earth.google-news-agriculture-food"]),
    ("CPIENGSL", "FRED US Energy CPI", "inflation", "macro", ["energy-inflation", "CPI", "gasoline"], ["earth.fred-cpiaucsl", "earth.eia-weekly-petroleum-balance"]),
    ("CUSR0000SAH1", "FRED US Shelter CPI", "inflation", "macro", ["shelter-inflation", "housing", "CPI"], ["earth.fred-cpiaucsl", "earth.fred-houst"]),
    ("CUUR0000SEHA", "FRED US Rent of Primary Residence CPI", "inflation", "macro", ["rent-inflation", "housing", "CPI"], ["earth.fred-cusr0000sah1", "earth.fred-cpiaucsl"]),
    ("BUSLOANS", "FRED US Commercial and Industrial Loans", "bank-credit", "credit", ["business-loans", "bank-credit", "lending"], ["earth.fred-loans", "earth.fred-dralacbn"]),
    ("CONSUMER", "FRED US Consumer Loans", "bank-credit", "credit", ["consumer-loans", "bank-credit", "credit-risk"], ["earth.fred-revolsl", "earth.fred-drcclacbs"]),
    ("REVOLSL", "FRED US Revolving Consumer Credit", "consumer-credit", "credit", ["revolving-credit", "credit-cards", "consumer"], ["earth.fred-consumer", "earth.fred-drcclacbs"]),
    ("BAMLC0A4CBBB", "FRED ICE BofA BBB Corporate Spread", "credit", "credit", ["BBB", "corporate-spreads", "credit-risk"], ["earth.fred-bamlc0a0cm", "earth.options-corporate-lqd"]),
    ("BAMLC0A4CBBBEY", "FRED ICE BofA BBB Corporate Effective Yield", "credit", "credit", ["BBB", "corporate-bonds", "effective-yield"], ["earth.fred-bamlc0a4cbbb", "earth.fred-bamlc0a0cmey"]),
    ("BAMLH0A1HYBB", "FRED ICE BofA BB High-Yield Spread", "credit", "credit", ["BB", "high-yield", "credit-spreads"], ["earth.fred-bamlh0a0hym2", "earth.options-highyield-hyg"]),
    ("BAMLH0A2HYB", "FRED ICE BofA B High-Yield Spread", "credit", "credit", ["B-rated", "high-yield", "credit-spreads"], ["earth.fred-bamlh0a1hybb", "earth.fred-bamlh0a0hym2"]),
    ("BAMLH0A3HYC", "FRED ICE BofA CCC High-Yield Spread", "credit", "credit", ["CCC", "high-yield", "distress", "credit-spreads"], ["earth.fred-bamlh0a2hyb", "earth.fred-bamlh0a0hym2"]),
    ("PPICMM", "FRED PPI Crude Materials", "producer-prices", "commodities", ["PPI", "crude-materials", "input-costs", "commodities"], ["earth.fred-ppiaco", "earth.google-news-energy-commodities"]),
    ("PPILFE", "FRED PPI Final Demand Less Foods and Energy", "producer-prices", "macro", ["core-PPI", "producer-prices", "inflation"], ["earth.fred-ppifis", "earth.fred-cpilfesl"]),
    ("CORESTICKM159SFRBATL", "FRED Sticky CPI", "inflation", "macro", ["sticky-inflation", "CPI", "inflation-persistence"], ["earth.fred-cpiaucsl", "earth.fred-medcpim158sfrbcle"]),
    ("MEDCPIM158SFRBCLE", "FRED Median CPI", "inflation", "macro", ["median-CPI", "inflation", "prices"], ["earth.fred-cpiaucsl", "earth.fred-corestickm159sfrbatl"]),
    ("GDI", "FRED Gross Domestic Income", "growth", "macro", ["GDI", "income", "growth"], ["earth.fred-gdpc1", "earth.fred-dspic96"]),
    ("GDPPOT", "FRED Real Potential GDP", "growth", "macro", ["potential-GDP", "output-gap", "growth"], ["earth.fred-gdpc1", "earth.fred-cfnai"]),
    ("POPTHM", "FRED US Population", "demographics", "macro", ["population", "demographics", "labor-force"], ["earth.fred-clf16ov", "earth.fred-gdpc1"]),
    ("MEPAINUSA672N", "FRED US Per Capita Personal Income", "income", "macro", ["personal-income", "households", "consumption"], ["earth.fred-dspic96", "earth.fred-psavert"]),
    ("USSTHPI", "FRED US All-Transactions House Price Index", "housing", "macro", ["house-prices", "housing", "real-estate"], ["earth.fred-csushpinsa", "earth.fred-mspus"]),
    ("HDTGPDUSQ163N", "FRED Household Debt to GDP", "credit", "credit", ["household-debt", "debt-to-GDP", "credit-risk"], ["earth.fred-tdsp", "earth.fred-totalsl"]),
    ("CPIEDUSL", "FRED US Education CPI", "inflation", "macro", ["education-inflation", "CPI", "services"], ["earth.fred-cpiaucsl", "earth.fred-cpilfesl"]),
    ("CPIHOSSL", "FRED US Housing CPI", "inflation", "macro", ["housing-inflation", "CPI", "shelter"], ["earth.fred-cusr0000sah1", "earth.fred-cpiaucsl"]),
    ("CPIMEDSL", "FRED US Medical Care CPI", "inflation", "macro", ["medical-inflation", "healthcare", "CPI"], ["earth.healthcaredive-healthcare-news", "earth.fred-cpiaucsl"]),
    ("CPITRNSL", "FRED US Transportation CPI", "inflation", "macro", ["transportation-inflation", "vehicles", "CPI"], ["earth.fred-cpiengsl", "earth.fred-cpiaucsl"]),
    ("CPIRECSL", "FRED US Recreation CPI", "inflation", "macro", ["recreation-inflation", "services", "CPI"], ["earth.fred-cpiaucsl", "earth.hoteldive-travel-news"]),
    ("DRSFRMACBS", "FRED Single-Family Mortgage Delinquency Rate", "credit", "credit", ["mortgage-delinquencies", "housing-credit", "banks"], ["earth.fred-mortgage30us", "earth.fred-ussthpi"]),
    ("CORCCACBS", "FRED Credit Card Charge-Off Rate", "credit", "credit", ["credit-card-chargeoffs", "consumer-credit", "bank-losses"], ["earth.fred-drcclacbs", "earth.fred-revolsl"]),
    ("CORALACBN", "FRED Agricultural Loan Charge-Off Rate", "credit", "credit", ["agricultural-loans", "chargeoffs", "farm-credit"], ["earth.fertilizerdaily-fertilizer-news", "earth.fred-pmaizmtusdm"]),
    ("CORBLACBS", "FRED Business Loan Charge-Off Rate", "credit", "credit", ["business-loan-chargeoffs", "commercial-credit", "bank-losses"], ["earth.fred-dralacbn", "earth.fred-busloans"]),
    ("CREACBW027SBOG", "FRED Commercial Real Estate Loans", "credit", "credit", ["commercial-real-estate", "bank-credit", "property-finance"], ["earth.commercialobserver-real-estate-news", "earth.fred-bamlc0a0cm"]),
    ("REALLN", "FRED Real Estate Loans", "credit", "credit", ["real-estate-loans", "bank-credit", "housing"], ["earth.fred-creacbw027sbog", "earth.fred-ussthpi"]),
    ("CMDEBT", "FRED Commercial Bank Total Debt Securities", "credit", "credit", ["bank-securities", "credit", "financial-system"], ["earth.fred-totbkcr", "earth.fred-walcl"]),
    ("DEXUSUK", "FRED US Dollar per British Pound", "currencies", "fx", ["GBPUSD", "sterling", "dollar"], ["earth.fred-dtwexbgs", "earth.bank-of-england-news"], "London financial center", 51.507, -0.128),
    ("DEXUSNZ", "FRED US Dollar per New Zealand Dollar", "currencies", "fx", ["NZDUSD", "dollar", "New-Zealand"], ["earth.fred-dtwexbgs", "earth.rnz-newzealand-business"], "Wellington financial center", -41.286, 174.776),
    ("DEXVZUS", "FRED Venezuelan Bolivar per US Dollar", "currencies", "fx", ["USDVES", "Venezuela", "dollar", "crisis"], ["earth.fred-dtwexbgs", "earth.google-news-latin-america-commodities"], "Caracas financial center", 10.481, -66.904),
    ("AMTMNO", "FRED Manufacturers New Orders", "manufacturing", "macro", ["manufacturing-orders", "industrial-demand", "growth"], ["earth.fred-dgorder", "earth.fred-indpro"]),
    ("NEWORDER", "FRED Durable Goods New Orders ex Defense", "manufacturing", "macro", ["durable-goods", "new-orders", "capital-goods"], ["earth.fred-dgorder", "earth.fred-amtmno"]),
    ("INVCMRMT", "FRED Manufacturing and Trade Inventories", "manufacturing", "macro", ["inventories", "supply-chain", "manufacturing"], ["earth.fred-isratio", "earth.fred-indpro"]),
    ("ISRATIO", "FRED Manufacturing and Trade Inventory Sales Ratio", "manufacturing", "macro", ["inventory-sales-ratio", "supply-chain", "recession"], ["earth.fred-invcmrmt", "earth.fred-amtmno"]),
    ("IPMAN", "FRED Manufacturing Industrial Production", "manufacturing", "macro", ["manufacturing-production", "industrial-output", "growth"], ["earth.fred-indpro", "earth.fred-tcu"]),
    ("IPMINE", "FRED Mining Industrial Production", "commodities", "commodities", ["mining-production", "energy-production", "metals"], ["earth.fred-indpro", "earth.miningcom-global-news"]),
    ("IPUTIL", "FRED Utilities Industrial Production", "utilities", "utilities", ["utility-production", "power-demand", "energy"], ["earth.utilitydive-power-news", "earth.fred-indpro"]),
    ("IPN213111N", "FRED Oil and Gas Extraction Production", "energy", "energy-commodity", ["oil-production", "gas-production", "energy-output"], ["earth.eia-weekly-petroleum-balance", "earth.rigzone-oilgas-news"], "Houston energy market", 29.76, -95.37),
    ("IPG3361T3S", "FRED Motor Vehicle and Parts Production", "manufacturing", "industrials", ["vehicle-production", "autos", "manufacturing"], ["earth.electrek-ev-energy-news", "earth.fred-ipman"]),
    ("BOPGSTB", "FRED US Goods and Services Trade Balance", "trade", "macro", ["trade-balance", "exports", "imports", "dollar"], ["earth.fred-expgs", "earth.fred-impgs"]),
    ("BOPGTB", "FRED US Goods Trade Balance", "trade", "macro", ["goods-trade", "trade-deficit", "manufacturing"], ["earth.fred-bopgstb", "earth.fred-invcmrmt"]),
    ("IEABC", "FRED US Current Account Balance", "trade", "macro", ["current-account", "external-balance", "dollar"], ["earth.fred-bopgstb", "earth.fred-dtwexbgs"]),
    ("DPRIME", "FRED Bank Prime Loan Rate", "credit", "rates", ["prime-rate", "bank-lending", "interest-rates"], ["earth.fred-fedfunds", "earth.fred-busloans"]),
    ("KCFSI", "FRED Kansas City Financial Stress Index", "financial-stress", "credit", ["financial-stress", "credit-risk", "liquidity"], ["earth.fred-nfci", "earth.fred-bamlh0a0hym2"]),
    ("BAA10YM", "FRED Baa Corporate Treasury Spread Monthly", "credit", "credit", ["corporate-spreads", "credit-risk", "rates"], ["earth.fred-baa", "earth.fred-bamlc0a0cm"]),
    ("DFII7", "FRED 7-Year TIPS Real Yield", "real-rates", "rates", ["TIPS", "real-yields", "inflation"], ["earth.fred-dfii10", "earth.fred-t5yie"]),
    ("DFII20", "FRED 20-Year TIPS Real Yield", "real-rates", "rates", ["TIPS", "real-yields", "duration"], ["earth.fred-dfii10", "earth.fred-dgs20"]),
    ("DFII30", "FRED 30-Year TIPS Real Yield", "real-rates", "rates", ["TIPS", "real-yields", "long-duration"], ["earth.fred-dfii20", "earth.fred-dgs30"]),
    ("WRESBAL", "FRED Reserve Balances with Federal Reserve Banks", "liquidity", "rates", ["reserve-balances", "bank-liquidity", "Fed"], ["earth.fred-walcl", "earth.fred-rrpontsyd"]),
    ("WRESCRT", "FRED Reserve Bank Credit", "liquidity", "rates", ["reserve-bank-credit", "Fed-liquidity", "balance-sheet"], ["earth.fred-walcl", "earth.fred-wresbal"]),
    ("WREPO", "FRED Fed Repurchase Agreements", "liquidity", "rates", ["repo", "money-markets", "liquidity"], ["earth.fred-sofr", "earth.fred-wresbal"]),
    ("WLCFLL", "FRED Fed Liquidity and Credit Facilities", "liquidity", "rates", ["liquidity-facilities", "discount-window", "financial-stress"], ["earth.fred-walcl", "earth.fred-kcfsi"]),
    ("OBFR", "FRED Overnight Bank Funding Rate", "money-markets", "rates", ["OBFR", "bank-funding", "money-markets"], ["earth.fred-sofr", "earth.fred-effr"]),
    ("SOFR180DAYAVG", "FRED 180-Day SOFR Average", "money-markets", "rates", ["SOFR", "term-SOFR", "money-markets"], ["earth.fred-sofr90dayavg", "earth.fred-sofr"]),
]
NEWS_AND_TRADING_SOURCES.extend([
    fred_series_source(*spec[:6], **(
        {"anchor_label": spec[6], "latitude": spec[7], "longitude": spec[8]} if len(spec) > 6 else {}
    ), **({"color": spec[9]} if len(spec) > 9 else {}))
    for spec in FRED_SERIES_SPECS
])



FRED_STATE_UNEMPLOYMENT_SPECS = [
    ("AL", "Alabama", "Montgomery", 32.38, -86.30), ("AK", "Alaska", "Juneau", 58.30, -134.42),
    ("AZ", "Arizona", "Phoenix", 33.45, -112.07), ("AR", "Arkansas", "Little Rock", 34.75, -92.29),
    ("CA", "California", "Sacramento", 38.58, -121.49), ("CO", "Colorado", "Denver", 39.74, -104.99),
    ("CT", "Connecticut", "Hartford", 41.76, -72.68), ("DE", "Delaware", "Dover", 39.16, -75.52),
    ("DC", "District of Columbia", "Washington", 38.90, -77.04), ("FL", "Florida", "Tallahassee", 30.44, -84.28),
    ("GA", "Georgia", "Atlanta", 33.75, -84.39), ("HI", "Hawaii", "Honolulu", 21.31, -157.86),
    ("ID", "Idaho", "Boise", 43.62, -116.20), ("IL", "Illinois", "Springfield", 39.78, -89.65),
    ("IN", "Indiana", "Indianapolis", 39.77, -86.16), ("IA", "Iowa", "Des Moines", 41.59, -93.62),
    ("KS", "Kansas", "Topeka", 39.05, -95.68), ("KY", "Kentucky", "Frankfort", 38.20, -84.87),
    ("LA", "Louisiana", "Baton Rouge", 30.45, -91.15), ("ME", "Maine", "Augusta", 44.31, -69.78),
    ("MD", "Maryland", "Annapolis", 38.98, -76.49), ("MA", "Massachusetts", "Boston", 42.36, -71.06),
    ("MI", "Michigan", "Lansing", 42.73, -84.56), ("MN", "Minnesota", "Saint Paul", 44.95, -93.09),
    ("MS", "Mississippi", "Jackson", 32.30, -90.18), ("MO", "Missouri", "Jefferson City", 38.58, -92.17),
    ("MT", "Montana", "Helena", 46.59, -112.04), ("NE", "Nebraska", "Lincoln", 40.81, -96.70),
    ("NV", "Nevada", "Carson City", 39.16, -119.77), ("NH", "New Hampshire", "Concord", 43.21, -71.54),
    ("NJ", "New Jersey", "Trenton", 40.22, -74.76), ("NM", "New Mexico", "Santa Fe", 35.69, -105.94),
    ("NY", "New York", "Albany", 42.65, -73.76), ("NC", "North Carolina", "Raleigh", 35.78, -78.64),
    ("ND", "North Dakota", "Bismarck", 46.81, -100.78), ("OH", "Ohio", "Columbus", 39.96, -83.00),
    ("OK", "Oklahoma", "Oklahoma City", 35.47, -97.52), ("OR", "Oregon", "Salem", 44.94, -123.04),
    ("PA", "Pennsylvania", "Harrisburg", 40.27, -76.88), ("RI", "Rhode Island", "Providence", 41.82, -71.41),
    ("SC", "South Carolina", "Columbia", 34.00, -81.03), ("SD", "South Dakota", "Pierre", 44.37, -100.35),
    ("TN", "Tennessee", "Nashville", 36.16, -86.78), ("TX", "Texas", "Austin", 30.27, -97.74),
    ("UT", "Utah", "Salt Lake City", 40.76, -111.89), ("VT", "Vermont", "Montpelier", 44.26, -72.58),
    ("VA", "Virginia", "Richmond", 37.54, -77.44), ("WA", "Washington", "Olympia", 47.04, -122.90),
    ("WV", "West Virginia", "Charleston", 38.35, -81.63), ("WI", "Wisconsin", "Madison", 43.07, -89.40),
    ("WY", "Wyoming", "Cheyenne", 41.14, -104.82),
]
NEWS_AND_TRADING_SOURCES.extend([
    fred_series_source(
        code + "UR", f"FRED {state} Unemployment Rate", "labor", "macro",
        [state, "state-unemployment", "labor-market", "regional-economy"],
        ["earth.fred-unrate", "earth.fred-civpart", "earth.fred-icsa"],
        anchor_label=f"{state} state capital", latitude=lat, longitude=lon, color="#93c5fd",
    )
    for code, state, capital, lat, lon in FRED_STATE_UNEMPLOYMENT_SPECS
])


NEWS_AND_TRADING_SOURCES.extend([
    fred_series_source(
        code + "ICLAIMS", f"FRED {state} Initial Unemployment Claims", "labor", "macro",
        [state, "initial-claims", "labor-market", "regional-economy"],
        ["earth.fred-icsa", "earth.fred-" + code.lower() + "ur", "earth.fred-unrate"],
        anchor_label=f"{state} state capital", latitude=lat, longitude=lon, color="#bfdbfe",
    )
    for code, state, capital, lat, lon in FRED_STATE_UNEMPLOYMENT_SPECS
])


NEWS_AND_TRADING_SOURCES.extend([
    fred_series_source(
        code + "CCLAIMS", f"FRED {state} Continued Unemployment Claims", "labor", "macro",
        [state, "continued-claims", "labor-market", "regional-economy"],
        ["earth.fred-ccsa", "earth.fred-" + code.lower() + "iclaims", "earth.fred-" + code.lower() + "ur"],
        anchor_label=f"{state} state capital", latitude=lat, longitude=lon, color="#dbeafe",
    )
    for code, state, capital, lat, lon in FRED_STATE_UNEMPLOYMENT_SPECS
])


NEWS_AND_TRADING_SOURCES.extend([
    fred_series_source(
        code + "NA", f"FRED {state} Nonfarm Payroll Employment", "labor", "macro",
        [state, "payroll-employment", "labor-market", "regional-economy"],
        ["earth.fred-payems", "earth.fred-" + code.lower() + "ur", "earth.fred-" + code.lower() + "iclaims"],
        anchor_label=f"{state} state capital", latitude=lat, longitude=lon, color="#eff6ff",
    )
    for code, state, capital, lat, lon in FRED_STATE_UNEMPLOYMENT_SPECS
])


NEWS_AND_TRADING_SOURCES.extend([
    fred_series_source(
        code + "LF", f"FRED {state} Civilian Labor Force", "labor", "macro",
        [state, "labor-force", "labor-market", "regional-economy"],
        ["earth.fred-clf16ov", "earth.fred-" + code.lower() + "na", "earth.fred-" + code.lower() + "ur"],
        anchor_label=f"{state} state capital", latitude=lat, longitude=lon, color="#f0f9ff",
    )
    for code, state, capital, lat, lon in FRED_STATE_UNEMPLOYMENT_SPECS
])


NEWS_AND_TRADING_SOURCES.extend([
    fred_series_source(
        code + "RGSP", f"FRED {state} Real GDP", "macro", "macro",
        [state, "state-gdp", "regional-economy", "growth"],
        ["earth.fred-gdpc1", "earth.fred-" + code.lower() + "na", "earth.fred-" + code.lower() + "lf"],
        anchor_label=f"{state} state capital", latitude=lat, longitude=lon, color="#f8fafc",
    )
    for code, state, capital, lat, lon in FRED_STATE_UNEMPLOYMENT_SPECS
])

NEWS_AND_TRADING_SOURCES.extend([
    fred_series_source(
        code + "PCPI", f"FRED {state} Per Capita Personal Income", "income", "macro",
        [state, "personal-income", "regional-economy", "consumption"],
        ["earth.fred-mepainusa672n", "earth.fred-" + code.lower() + "rgsp", "earth.fred-" + code.lower() + "na"],
        anchor_label=f"{state} state capital", latitude=lat, longitude=lon, color="#ffffff",
    )
    for code, state, capital, lat, lon in FRED_STATE_UNEMPLOYMENT_SPECS
])


NEWS_AND_TRADING_SOURCES.extend([
    fred_series_source(
        code + "STHPI", f"FRED {state} House Price Index", "housing", "macro",
        [state, "state-housing", "home-prices", "regional-economy"],
        ["earth.fred-csushpinsa", "earth.fred-" + code.lower() + "pcpi", "earth.fred-" + code.lower() + "rgsp"],
        anchor_label=f"{state} state capital", latitude=lat, longitude=lon, color="#f0fdf4",
    )
    for code, state, capital, lat, lon in FRED_STATE_UNEMPLOYMENT_SPECS
])

NEWS_AND_TRADING_SOURCES.extend([
    fred_series_source(
        code + "POP", f"FRED {state} Resident Population", "demographics", "macro",
        [state, "state-population", "demographics", "regional-economy"],
        ["earth.fred-popthm", "earth.fred-" + code.lower() + "lf", "earth.fred-" + code.lower() + "rgsp"],
        anchor_label=f"{state} state capital", latitude=lat, longitude=lon, color="#f7fee7",
    )
    for code, state, capital, lat, lon in FRED_STATE_UNEMPLOYMENT_SPECS
])


FRED_STATE_CONS_CODES = {'AL','AK','AZ','AR','CA','CO','CT','FL','GA','ID','IL','IN','IA','KS','KY','LA','ME','MA','MI','MN','MS','MO','MT','NV','NH','NJ','NM','NY','NC','ND','OH','OK','OR','PA','RI','SC','SD','TN','TX','UT','VT','VA','WA','WV','WI','WY'}
FRED_STATE_TRAD_CODES = {'AL','AK','AZ','AR','CA','CO','CT','DE','FL','GA','HI','ID','IL','IN','IA','KS','KY','LA','ME','MD','MA','MI','MN','MS','MO','MT','NE','NV','NH','NJ','NM','NY','NC','ND','OH','OK','OR','PA','RI','SC','SD','TN','TX','UT','VT','VA','WA','WV','WI','WY'}

NEWS_AND_TRADING_SOURCES.extend([
    fred_series_source(code + "HOWN", f"FRED {state} Homeownership Rate", "housing", "macro", [state,"homeownership","housing","regional-economy"], ["earth.fred-ussthpi", "earth.fred-"+code.lower()+"sthpi", "earth.fred-"+code.lower()+"pop"], anchor_label=f"{state} state capital", latitude=lat, longitude=lon, color="#ecfdf5")
    for code,state,capital,lat,lon in FRED_STATE_UNEMPLOYMENT_SPECS
])
NEWS_AND_TRADING_SOURCES.extend([
    fred_series_source(code + "MFGN", f"FRED {state} Manufacturing Employment", "labor", "macro", [state,"manufacturing-employment","labor-market","industrial-production"], ["earth.fred-payems", "earth.fred-"+code.lower()+"na", "earth.fred-"+code.lower()+"rgsp"], anchor_label=f"{state} state capital", latitude=lat, longitude=lon, color="#eef2ff")
    for code,state,capital,lat,lon in FRED_STATE_UNEMPLOYMENT_SPECS
])
NEWS_AND_TRADING_SOURCES.extend([
    fred_series_source(code + "GOVT", f"FRED {state} Government Employment", "labor", "macro", [state,"government-employment","labor-market","public-sector"], ["earth.fred-payems", "earth.fred-"+code.lower()+"na", "earth.treasury-monthly-outlays"], anchor_label=f"{state} state capital", latitude=lat, longitude=lon, color="#f5f3ff")
    for code,state,capital,lat,lon in FRED_STATE_UNEMPLOYMENT_SPECS
])
NEWS_AND_TRADING_SOURCES.extend([
    fred_series_source(code + "CONS", f"FRED {state} Construction Employment", "labor", "macro", [state,"construction-employment","labor-market","housing"], ["earth.fred-payems", "earth.fred-"+code.lower()+"sthpi", "earth.fred-"+code.lower()+"na"], anchor_label=f"{state} state capital", latitude=lat, longitude=lon, color="#fff7ed")
    for code,state,capital,lat,lon in FRED_STATE_UNEMPLOYMENT_SPECS if code in FRED_STATE_CONS_CODES
])
NEWS_AND_TRADING_SOURCES.extend([
    fred_series_source(code + "TRAD", f"FRED {state} Trade Transportation Utilities Employment", "labor", "macro", [state,"trade-employment","transportation-employment","utilities-employment"], ["earth.fred-payems", "earth.fred-"+code.lower()+"na", "earth.fred-"+code.lower()+"rgsp"], anchor_label=f"{state} state capital", latitude=lat, longitude=lon, color="#fffbeb")
    for code,state,capital,lat,lon in FRED_STATE_UNEMPLOYMENT_SPECS if code in FRED_STATE_TRAD_CODES
])


FRED_STATE_FIRE_CODES = {'AL','AK','AZ','AR','CA','CO','CT','DE','FL','GA','ID','IL','IN','IA','KS','KY','LA','ME','MD','MA','MI','MN','MO','MT','NE','NV','NH','NJ','NM','NY','NC','ND','OH','OK','OR','PA','RI','SC','SD','TN','TX','UT','VT','VA','WA','WV','WI'}
FRED_STATE_PBSV_CODES = {'AL','AK','AZ','AR','CA','CO','CT','DE','FL','GA','HI','ID','IL','IN','IA','KS','KY','LA','ME','MD','MA','MI','MN','MS','MO','MT','NE','NV','NH','NJ','NM','NY','NC','ND','OH','OK','OR','PA','RI','SC','SD','TN','TX','UT','VT','WA','WV','WI','WY'}
NEWS_AND_TRADING_SOURCES.extend([fred_series_source(code+"FIRE",f"FRED {state} Financial Activities Employment","labor","macro",[state,"financial-employment","labor-market","banks-insurance-realestate"],["earth.fred-payems","earth.fred-"+code.lower()+"na","earth.fred-"+code.lower()+"sthpi"],anchor_label=f"{state} state capital",latitude=lat,longitude=lon,color="#ecfeff") for code,state,capital,lat,lon in FRED_STATE_UNEMPLOYMENT_SPECS if code in FRED_STATE_FIRE_CODES])
NEWS_AND_TRADING_SOURCES.extend([fred_series_source(code+"PBSV",f"FRED {state} Professional Business Services Employment","labor","macro",[state,"professional-services","business-services","labor-market"],["earth.fred-payems","earth.fred-"+code.lower()+"na","earth.fred-"+code.lower()+"rgsp"],anchor_label=f"{state} state capital",latitude=lat,longitude=lon,color="#f0f9ff") for code,state,capital,lat,lon in FRED_STATE_UNEMPLOYMENT_SPECS if code in FRED_STATE_PBSV_CODES])


FRED_STATE_INFO_CODES = {'AL','AK','AZ','AR','CO','CT','DE','DC','FL','GA','ID','IL','IN','IA','KS','KY','LA','ME','MD','MA','MI','MN','MS','MO','MT','NE','NH','NJ','NY','NC','ND','OH','OK','PA','SC','SD','TN','TX','UT','VA','WA','WI','WY'}

NEWS_AND_TRADING_SOURCES.extend([fred_series_source(code+"LEIH",f"FRED {state} Leisure and Hospitality Employment","labor","macro",[state,"leisure-hospitality","labor-market","consumer-services"],["earth.fred-payems","earth.fred-"+code.lower()+"na","earth.fred-"+code.lower()+"pcpi"],anchor_label=f"{state} state capital",latitude=lat,longitude=lon,color="#fefce8") for code,state,capital,lat,lon in FRED_STATE_UNEMPLOYMENT_SPECS])
NEWS_AND_TRADING_SOURCES.extend([fred_series_source(code+"INFO",f"FRED {state} Information Employment","labor","macro",[state,"information-employment","labor-market","media-telecom-technology"],["earth.fred-payems","earth.fred-"+code.lower()+"na","earth.fred-"+code.lower()+"rgsp"],anchor_label=f"{state} state capital",latitude=lat,longitude=lon,color="#f0fdfa") for code,state,capital,lat,lon in FRED_STATE_UNEMPLOYMENT_SPECS if code in FRED_STATE_INFO_CODES])


FRED_STATE_EDUH_CODES = {'AL','AK','AZ','AR','CA','CO','CT','DE','FL','GA','HI','ID','IL','IN','IA','KS','KY','LA','ME','MD','MA','MI','MN','MO','MT','NE','NV','NH','NJ','NM','NY','NC','ND','OH','OK','OR','PA','RI','SC','SD','TX','UT','VT','VA','WA','WV','WI'}
FRED_STATE_NRMN_CODES = {'AK','AZ','AR','CA','CO','ID','IA','KS','KY','ME','MA','MI','MN','MT','NV','NM','NY','ND','OH','OK','OR','PA','SD','TX','UT','VA','WA','WV','WI','WY'}

NEWS_AND_TRADING_SOURCES.extend([fred_series_source(code+"EDUH",f"FRED {state} Education and Health Services Employment","labor","macro",[state,"education-health-employment","labor-market","healthcare-education"],["earth.fred-payems","earth.fred-"+code.lower()+"na","earth.fred-"+code.lower()+"rgsp"],anchor_label=f"{state} state capital",latitude=lat,longitude=lon,color="#fdf2f8") for code,state,capital,lat,lon in FRED_STATE_UNEMPLOYMENT_SPECS if code in FRED_STATE_EDUH_CODES])
NEWS_AND_TRADING_SOURCES.extend([fred_series_source(code+"NRMN",f"FRED {state} Mining and Logging Employment","labor","macro",[state,"mining-logging-employment","labor-market","energy-materials"],["earth.fred-payems","earth.fred-"+code.lower()+"na","earth.fred-"+code.lower()+"rgsp"],anchor_label=f"{state} state capital",latitude=lat,longitude=lon,color="#f7fee7") for code,state,capital,lat,lon in FRED_STATE_UNEMPLOYMENT_SPECS if code in FRED_STATE_NRMN_CODES])
NEWS_AND_TRADING_SOURCES.extend([fred_series_source(code+"SRVO",f"FRED {state} Other Services Employment","labor","macro",[state,"other-services-employment","labor-market","consumer-services"],["earth.fred-payems","earth.fred-"+code.lower()+"na","earth.fred-"+code.lower()+"pcpi"],anchor_label=f"{state} state capital",latitude=lat,longitude=lon,color="#faf5ff") for code,state,capital,lat,lon in FRED_STATE_UNEMPLOYMENT_SPECS])

JOLTS_INDUSTRY_SPECS = [
    ("JTS1000JOL","FRED Total Private Job Openings","job-openings"),("JTS2300JOL","FRED Construction Job Openings","construction-job-openings"),("JTS3000JOL","FRED Manufacturing Job Openings","manufacturing-job-openings"),("JTS3200JOL","FRED Durable Goods Manufacturing Job Openings","durable-goods-job-openings"),("JTS4400JOL","FRED Retail Trade Job Openings","retail-job-openings"),("JTS540099JOL","FRED Professional Business Services Job Openings","professional-services-job-openings"),("JTS6200JOL","FRED Health Care Social Assistance Job Openings","healthcare-job-openings"),("JTS7000JOL","FRED Leisure Hospitality Job Openings","leisure-hospitality-job-openings"),("JTS7200JOL","FRED Accommodation Food Services Job Openings","accommodation-food-job-openings"),("JTS9000JOL","FRED Government Job Openings","government-job-openings"),
    ("JTSHIL","FRED Total Nonfarm Hires","hires"),("JTS1000HIL","FRED Total Private Hires","private-hires"),("JTS2300HIL","FRED Construction Hires","construction-hires"),("JTS3000HIL","FRED Manufacturing Hires","manufacturing-hires"),("JTS3200HIL","FRED Durable Goods Manufacturing Hires","durable-goods-hires"),("JTS4400HIL","FRED Retail Trade Hires","retail-hires"),("JTS540099HIL","FRED Professional Business Services Hires","professional-services-hires"),("JTS6000HIL","FRED Private Education Health Services Hires","education-health-hires"),("JTS6200HIL","FRED Health Care Social Assistance Hires","healthcare-hires"),("JTS7000HIL","FRED Leisure Hospitality Hires","leisure-hospitality-hires"),("JTS7200HIL","FRED Accommodation Food Services Hires","accommodation-food-hires"),("JTS9000HIL","FRED Government Hires","government-hires"),
]
NEWS_AND_TRADING_SOURCES.extend([
    fred_series_source(series,name,"labor","macro",[keyword,"labor-market","jolts","employment"],["earth.fred-jtsjol","earth.fred-payems","earth.fred-unrate"],color="#fef9c3")
    for series,name,keyword in JOLTS_INDUSTRY_SPECS
])

JOLTS_QUITS_SPECS = [
    ("JTSQUL","FRED Total Nonfarm Quits","quits"),("JTS1000QUL","FRED Total Private Quits","private-quits"),("JTS2300QUL","FRED Construction Quits","construction-quits"),("JTS3000QUL","FRED Manufacturing Quits","manufacturing-quits"),("JTS4000QUL","FRED Trade Transportation Utilities Quits","trade-transportation-utilities-quits"),("JTS4400QUL","FRED Retail Trade Quits","retail-quits"),("JTS540099QUL","FRED Professional Business Services Quits","professional-services-quits"),("JTS6200QUL","FRED Health Care Social Assistance Quits","healthcare-quits"),("JTS7000QUL","FRED Leisure Hospitality Quits","leisure-hospitality-quits"),("JTS7100QUL","FRED Arts Entertainment Recreation Quits","arts-entertainment-recreation-quits"),("JTS7200QUL","FRED Accommodation Food Services Quits","accommodation-food-quits"),
]
NEWS_AND_TRADING_SOURCES.extend([
    fred_series_source(series,name,"labor","macro",[keyword,"labor-market","jolts","labor-turnover"],["earth.fred-jtsjol","earth.fred-jtshil","earth.fred-unrate"],color="#fff7ed")
    for series,name,keyword in JOLTS_QUITS_SPECS
])

JOLTS_SEPARATIONS_SPECS = [
    ("JTSTSL","FRED Total Nonfarm Separations","separations"),("JTS1000TSL","FRED Total Private Separations","private-separations"),("JTS2300TSL","FRED Construction Separations","construction-separations"),("JTS3000TSL","FRED Manufacturing Separations","manufacturing-separations"),("JTS3200TSL","FRED Durable Goods Manufacturing Separations","durable-goods-separations"),("JTS4000TSL","FRED Trade Transportation Utilities Separations","trade-transportation-utilities-separations"),("JTS4400TSL","FRED Retail Trade Separations","retail-separations"),("JTS540099TSL","FRED Professional Business Services Separations","professional-services-separations"),("JTS6000TSL","FRED Private Education Health Services Separations","education-health-separations"),("JTS6200TSL","FRED Health Care Social Assistance Separations","healthcare-separations"),("JTS7000TSL","FRED Leisure Hospitality Separations","leisure-hospitality-separations"),("JTS7100TSL","FRED Arts Entertainment Recreation Separations","arts-entertainment-recreation-separations"),("JTS7200TSL","FRED Accommodation Food Services Separations","accommodation-food-separations"),("JTS9000TSL","FRED Government Separations","government-separations"),
]
NEWS_AND_TRADING_SOURCES.extend([
    fred_series_source(series,name,"labor","macro",[keyword,"labor-market","jolts","labor-turnover"],["earth.fred-jtsqul","earth.fred-jtshil","earth.fred-unrate"],color="#fff1f2")
    for series,name,keyword in JOLTS_SEPARATIONS_SPECS
])

JOLTS_LAYOFFS_SPECS = [
    ("JTULDL","FRED Total Nonfarm Layoffs and Discharges NSA","layoffs-discharges"),("JTU1000LDL","FRED Total Private Layoffs and Discharges NSA","private-layoffs"),("JTU2300LDL","FRED Construction Layoffs and Discharges NSA","construction-layoffs"),("JTU3000LDL","FRED Manufacturing Layoffs and Discharges NSA","manufacturing-layoffs"),("JTU3200LDL","FRED Durable Goods Manufacturing Layoffs and Discharges NSA","durable-goods-layoffs"),("JTU4000LDL","FRED Trade Transportation Utilities Layoffs and Discharges NSA","trade-transportation-utilities-layoffs"),("JTU4400LDL","FRED Retail Trade Layoffs and Discharges NSA","retail-layoffs"),("JTU540099LDL","FRED Professional Business Services Layoffs and Discharges NSA","professional-services-layoffs"),("JTU6000LDL","FRED Private Education Health Services Layoffs and Discharges NSA","education-health-layoffs"),("JTU6200LDL","FRED Health Care Social Assistance Layoffs and Discharges NSA","healthcare-layoffs"),("JTU7000LDL","FRED Leisure Hospitality Layoffs and Discharges NSA","leisure-hospitality-layoffs"),("JTU7100LDL","FRED Arts Entertainment Recreation Layoffs and Discharges NSA","arts-entertainment-recreation-layoffs"),("JTU7200LDL","FRED Accommodation Food Services Layoffs and Discharges NSA","accommodation-food-layoffs"),("JTU9000LDL","FRED Government Layoffs and Discharges NSA","government-layoffs"),
]
NEWS_AND_TRADING_SOURCES.extend([
    fred_series_source(series,name,"labor","macro",[keyword,"labor-market","jolts","layoffs","labor-turnover"],["earth.fred-jtstsl","earth.fred-jtsqul","earth.fred-unrate"],color="#fef2f2")
    for series,name,keyword in JOLTS_LAYOFFS_SPECS
])

NATIONAL_SECTOR_EMPLOYMENT_SPECS = [
    ("USPRIV","FRED Total Private Payroll Employment","private-payrolls"),("USMINE","FRED Mining and Logging Payroll Employment","mining-logging-payrolls"),("USCONS","FRED Construction Payroll Employment","construction-payrolls"),("MANEMP","FRED Manufacturing Payroll Employment","manufacturing-payrolls"),("DMANEMP","FRED Durable Goods Manufacturing Payroll Employment","durable-goods-payrolls"),("NDMANEMP","FRED Nondurable Goods Manufacturing Payroll Employment","nondurable-goods-payrolls"),("USTPU","FRED Trade Transportation Utilities Payroll Employment","trade-transportation-utilities-payrolls"),("USWTRADE","FRED Wholesale Trade Payroll Employment","wholesale-trade-payrolls"),("USTRADE","FRED Retail Trade Payroll Employment","retail-trade-payrolls"),("USINFO","FRED Information Payroll Employment","information-payrolls"),("USFIRE","FRED Financial Activities Payroll Employment","financial-activities-payrolls"),("USPBS","FRED Professional Business Services Payroll Employment","professional-business-services-payrolls"),("USEHS","FRED Private Education Health Services Payroll Employment","education-health-payrolls"),("USLAH","FRED Leisure and Hospitality Payroll Employment","leisure-hospitality-payrolls"),("USSERV","FRED Other Services Payroll Employment","other-services-payrolls"),("USGOVT","FRED Government Payroll Employment","government-payrolls"),
]
NEWS_AND_TRADING_SOURCES.extend([
    fred_series_source(series,name,"labor","macro",[keyword,"labor-market","payrolls","employment"],["earth.fred-payems","earth.fred-unrate","earth.fred-jtshil"],color="#f0fdf4")
    for series,name,keyword in NATIONAL_SECTOR_EMPLOYMENT_SPECS
])

CES_WAGE_HOURS_SPECS = [
    ("CES0500000003","FRED Total Private Average Hourly Earnings","total-private-wages"),
    ("CES1000000003","FRED Mining and Logging Average Hourly Earnings","mining-logging-wages"),
    ("CES2000000003","FRED Construction Average Hourly Earnings","construction-wages"),
    ("CES3000000003","FRED Manufacturing Average Hourly Earnings","manufacturing-wages"),
    ("CES4142000003","FRED Wholesale Trade Average Hourly Earnings","wholesale-trade-wages"),
    ("CES4200000003","FRED Retail Trade Average Hourly Earnings","retail-trade-wages"),
    ("CES4300000003","FRED Transportation and Warehousing Average Hourly Earnings","transportation-warehousing-wages"),
    ("CES4422000003","FRED Utilities Average Hourly Earnings","utilities-wages"),
    ("CES5000000003","FRED Information Average Hourly Earnings","information-wages"),
    ("CES5500000003","FRED Financial Activities Average Hourly Earnings","financial-activities-wages"),
    ("CES6000000003","FRED Professional and Business Services Average Hourly Earnings","professional-business-services-wages"),
    ("CES6500000003","FRED Private Education and Health Services Average Hourly Earnings","private-education-health-services-wages"),
    ("CES7000000003","FRED Leisure and Hospitality Average Hourly Earnings","leisure-hospitality-wages"),
    ("CES8000000003","FRED Other Services Average Hourly Earnings","other-services-wages"),
    ("AWHAETP","FRED Total Private Average Weekly Hours","total-private-hours"),
    ("AWHAEMAL","FRED Mining and Logging Average Weekly Hours","mining-logging-hours"),
    ("AWHAECON","FRED Construction Average Weekly Hours","construction-hours"),
    ("AWHAEMAN","FRED Manufacturing Average Weekly Hours","manufacturing-hours"),
    ("AWHAEWT","FRED Wholesale Trade Average Weekly Hours","wholesale-trade-hours"),
    ("AWHAERT","FRED Retail Trade Average Weekly Hours","retail-trade-hours"),
    ("AWHAETAW","FRED Transportation and Warehousing Average Weekly Hours","transportation-warehousing-hours"),
    ("AWHAEUTIL","FRED Utilities Average Weekly Hours","utilities-hours"),
    ("AWHAEINFO","FRED Information Average Weekly Hours","information-hours"),
    ("AWHAEFA","FRED Financial Activities Average Weekly Hours","financial-activities-hours"),
    ("AWHAEPBS","FRED Professional and Business Services Average Weekly Hours","professional-business-services-hours"),
    ("AWHAEEHS","FRED Private Education and Health Services Average Weekly Hours","private-education-health-services-hours"),
    ("AWHAELAH","FRED Leisure and Hospitality Average Weekly Hours","leisure-hospitality-hours"),
    ("AWHAEOS","FRED Other Services Average Weekly Hours","other-services-hours"),
]
NEWS_AND_TRADING_SOURCES.extend([
    fred_series_source(series,name,"labor","macro",[keyword,"labor-market","wage-pressure","hours-worked","inflation"],["earth.fred-payems","earth.fred-cpiaucsl","earth.fred-uspriv"],color="#fffbeb")
    for series,name,keyword in CES_WAGE_HOURS_SPECS
])

CES_WEEKLY_EARNINGS_SPECS = [
    ("CES0500000011","FRED Total Private Average Weekly Earnings","total-private-weekly-earnings"),
    ("CES1000000011","FRED Mining and Logging Average Weekly Earnings","mining-logging-weekly-earnings"),
    ("CES2000000011","FRED Construction Average Weekly Earnings","construction-weekly-earnings"),
    ("CES3000000011","FRED Manufacturing Average Weekly Earnings","manufacturing-weekly-earnings"),
    ("CES4142000011","FRED Wholesale Trade Average Weekly Earnings","wholesale-trade-weekly-earnings"),
    ("CES4200000011","FRED Retail Trade Average Weekly Earnings","retail-trade-weekly-earnings"),
    ("CES4300000011","FRED Transportation and Warehousing Average Weekly Earnings","transportation-warehousing-weekly-earnings"),
    ("CES4422000011","FRED Utilities Average Weekly Earnings","utilities-weekly-earnings"),
    ("CES5000000011","FRED Information Average Weekly Earnings","information-weekly-earnings"),
    ("CES5500000011","FRED Financial Activities Average Weekly Earnings","financial-activities-weekly-earnings"),
    ("CES6000000011","FRED Professional and Business Services Average Weekly Earnings","professional-business-services-weekly-earnings"),
    ("CES6500000011","FRED Private Education and Health Services Average Weekly Earnings","private-education-health-services-weekly-earnings"),
    ("CES7000000011","FRED Leisure and Hospitality Average Weekly Earnings","leisure-hospitality-weekly-earnings"),
    ("CES8000000011","FRED Other Services Average Weekly Earnings","other-services-weekly-earnings"),
]
NEWS_AND_TRADING_SOURCES.extend([
    fred_series_source(series,name,"labor","macro",[keyword,"labor-market","wage-pressure","consumer-income"],["earth.fred-payems","earth.fred-cpiaucsl","earth.fred-uspriv"],color="#fefce8")
    for series,name,keyword in CES_WEEKLY_EARNINGS_SPECS
])

JOLTS_RATE_INDUSTRY_SPECS = [
    ("","Total Nonfarm"),("1000","Total Private"),("2300","Construction"),("3000","Manufacturing"),("3200","Durable Goods Manufacturing"),("4000","Trade Transportation Utilities"),("4400","Retail Trade"),("540099","Professional and Business Services"),("6000","Private Education and Health Services"),("6200","Health Care and Social Assistance"),("7000","Leisure and Hospitality"),("7100","Arts Entertainment and Recreation"),("7200","Accommodation and Food Services"),("9000","Government"),
]
JOLTS_RATE_METRIC_SPECS = [
    ("JOR","Job Openings Rate","job-openings-rate"),("HIR","Hires Rate","hires-rate"),("QUR","Quits Rate","quits-rate"),("TSR","Total Separations Rate","separations-rate"),
]
NEWS_AND_TRADING_SOURCES.extend([
    fred_series_source("JTS"+industry+metric,"FRED "+industry_name+" "+metric_name,"labor","macro",["JOLTS",keyword,"labor-market","labor-turnover","employment-demand"],["earth.fred-jtshil","earth.fred-payems","earth.fred-unrate"],color="#f8fafc")
    for industry,industry_name in JOLTS_RATE_INDUSTRY_SPECS
    for metric,metric_name,keyword in JOLTS_RATE_METRIC_SPECS
])

JOLTS_LAYOFF_RATE_SPECS = [
    ("JTSLDR","FRED Total Nonfarm Layoffs and Discharges Rate","total-nonfarm-layoffs-rate"),
    ("JTS1000LDR","FRED Total Private Layoffs and Discharges Rate","total-private-layoffs-rate"),
    ("JTS9000LDR","FRED Government Layoffs and Discharges Rate","government-layoffs-rate"),
    ("JTULDR","FRED Total Nonfarm Layoffs and Discharges Rate NSA","total-nonfarm-layoffs-rate-nsa"),
    ("JTU1000LDR","FRED Total Private Layoffs and Discharges Rate NSA","total-private-layoffs-rate-nsa"),
    ("JTU2300LDR","FRED Construction Layoffs and Discharges Rate NSA","construction-layoffs-rate-nsa"),
    ("JTU3000LDR","FRED Manufacturing Layoffs and Discharges Rate NSA","manufacturing-layoffs-rate-nsa"),
    ("JTU3200LDR","FRED Durable Goods Manufacturing Layoffs and Discharges Rate NSA","durable-goods-manufacturing-layoffs-rate-nsa"),
    ("JTU4000LDR","FRED Trade Transportation Utilities Layoffs and Discharges Rate NSA","trade-transportation-utilities-layoffs-rate-nsa"),
    ("JTU4400LDR","FRED Retail Trade Layoffs and Discharges Rate NSA","retail-trade-layoffs-rate-nsa"),
    ("JTU540099LDR","FRED Professional and Business Services Layoffs and Discharges Rate NSA","professional-and-business-services-layoffs-rate-nsa"),
    ("JTU6000LDR","FRED Private Education and Health Services Layoffs and Discharges Rate NSA","private-education-and-health-services-layoffs-rate-nsa"),
    ("JTU6200LDR","FRED Health Care and Social Assistance Layoffs and Discharges Rate NSA","health-care-and-social-assistance-layoffs-rate-nsa"),
    ("JTU7000LDR","FRED Leisure and Hospitality Layoffs and Discharges Rate NSA","leisure-and-hospitality-layoffs-rate-nsa"),
    ("JTU7100LDR","FRED Arts Entertainment and Recreation Layoffs and Discharges Rate NSA","arts-entertainment-and-recreation-layoffs-rate-nsa"),
    ("JTU7200LDR","FRED Accommodation and Food Services Layoffs and Discharges Rate NSA","accommodation-and-food-services-layoffs-rate-nsa"),
    ("JTU9000LDR","FRED Government Layoffs and Discharges Rate NSA","government-layoffs-rate-nsa"),
]
NEWS_AND_TRADING_SOURCES.extend([
    fred_series_source(series,name,"labor","macro",[keyword,"labor-market","labor-turnover","layoffs","employment-risk"],["earth.fred-unrate","earth.fred-icsa","earth.fred-payems"],color="#fafafa")
    for series,name,keyword in JOLTS_LAYOFF_RATE_SPECS
])

NEWS_AND_TRADING_SOURCES.extend([
    fred_series_source(code+"PHCI",f"FRED {state} Coincident Economic Activity Index","growth","macro",[state,"coincident-index","regional-growth","recession-risk"],["earth.fred-usphci","earth.fred-"+code.lower()+"na","earth.fred-"+code.lower()+"rgsp"],anchor_label=f"{state} state capital",latitude=lat,longitude=lon,color="#fefce8")
    for code,state,capital,lat,lon in FRED_STATE_UNEMPLOYMENT_SPECS
    if code != "DC"
])
NEWS_AND_TRADING_SOURCES.append(
    fred_series_source("USPHCI","FRED US Coincident Economic Activity Index","growth","macro",["united-states","coincident-index","growth","recession-risk"],["earth.fred-gdpc1","earth.fred-payems","earth.fred-recprousm156n"],color="#fefce8")
)

JOLTS_OTHER_SEPARATION_RATE_SPECS = [
    ("JTSOSR","FRED Total Nonfarm Other Separations Rate","total-nonfarm-other-separations-rate"),("JTS1000OSR","FRED Total Private Other Separations Rate","total-private-other-separations-rate"),("JTS9000OSR","FRED Government Other Separations Rate","government-other-separations-rate"),
]
NEWS_AND_TRADING_SOURCES.extend([
    fred_series_source(series,name,"labor","macro",["JOLTS",keyword,"labor-market","labor-turnover","employment-risk"],["earth.fred-jtstsr","earth.fred-unrate","earth.fred-payems"],color="#f8fafc")
    for series,name,keyword in JOLTS_OTHER_SEPARATION_RATE_SPECS
])

ECI_COMPENSATION_SPECS = [
    ("ECIWAG","FRED Private Industry Wages and Salaries Employment Cost Index","private-wages-eci"),("ECIBEN","FRED Private Industry Benefits Employment Cost Index","private-benefits-eci"),("ECICONWAG","FRED Construction Wages and Salaries Employment Cost Index","construction-wages-eci"),("ECIMANWAG","FRED Manufacturing Wages and Salaries Employment Cost Index","manufacturing-wages-eci"),("ECIMANBEN","FRED Manufacturing Benefits Employment Cost Index","manufacturing-benefits-eci"),("ECISRVWAG","FRED Service Occupations Wages and Salaries Employment Cost Index","service-wages-eci"),("ECISRVBEN","FRED Service Occupations Benefits Employment Cost Index","service-benefits-eci"),
]
NEWS_AND_TRADING_SOURCES.extend([
    fred_series_source(series,name,"labor","macro",[keyword,"employment-cost","wage-pressure","inflation"],["earth.fred-eciallciv","earth.fred-ces0500000003","earth.fred-cpiaucsl"],color="#fff7ed")
    for series,name,keyword in ECI_COMPENSATION_SPECS
])

ECI_DETAIL_WAGE_SPECS = [
    ("CIS202G000000000I","FRED Goods-Producing Industries Wages and Salaries Employment Cost Index","goods-producing-wages-eci"),
    ("CIS202S000000000I","FRED Service-Providing Industries Wages and Salaries Employment Cost Index","service-providing-wages-eci"),
    ("CIS2023211000000I","FRED Aircraft Manufacturing Wages and Salaries Employment Cost Index","aircraft-manufacturing-wages-eci"),
    ("CIS2024000000000I","FRED Trade Transportation and Utilities Wages and Salaries Employment Cost Index","trade-transportation-utilities-wages-eci"),
    ("CIU2024110000000I","FRED Wholesale Trade Wages and Salaries Employment Cost Index","wholesale-trade-wages-eci"),
    ("CIS2024120000000I","FRED Retail Trade Wages and Salaries Employment Cost Index","retail-trade-wages-eci"),
    ("CIS2024300000000I","FRED Transportation and Warehousing Wages and Salaries Employment Cost Index","transportation-warehousing-wages-eci"),
    ("CIS2024400000000I","FRED Utilities Wages and Salaries Employment Cost Index","utilities-wages-eci"),
    ("CIS2025100000000I","FRED Information Wages and Salaries Employment Cost Index","information-wages-eci"),
    ("CIS202520A000000I","FRED Financial Activities Wages and Salaries Employment Cost Index","financial-activities-wages-eci"),
    ("CIS2025200000000I","FRED Finance and Insurance Wages and Salaries Employment Cost Index","finance-insurance-wages-eci"),
    ("CIS2025240000000I","FRED Insurance Carriers Wages and Salaries Employment Cost Index","insurance-carriers-wages-eci"),
    ("CIU2025300000000I","FRED Real Estate and Rental and Leasing Wages and Salaries Employment Cost Index","real-estate-rental-leasing-wages-eci"),
    ("CIS202540A000000I","FRED Professional and Business Services Wages and Salaries Employment Cost Index","professional-business-services-wages-eci"),
    ("CIS2025400000000I","FRED Professional Scientific and Technical Services Wages and Salaries Employment Cost Index","professional-scientific-technical-wages-eci"),
    ("CIS2025600000000I","FRED Administrative and Waste Services Wages and Salaries Employment Cost Index","administrative-waste-services-wages-eci"),
    ("CIS2026100000000I","FRED Education Services Wages and Salaries Employment Cost Index","education-services-wages-eci"),
    ("CIS2026200000000I","FRED Health Care and Social Assistance Wages and Salaries Employment Cost Index","healthcare-social-assistance-wages-eci"),
    ("CIS2026220000000I","FRED Hospitals Wages and Salaries Employment Cost Index","hospitals-wages-eci"),
    ("CIU2026231000000I","FRED Nursing Care Facilities Wages and Salaries Employment Cost Index","nursing-care-facilities-wages-eci"),
    ("CIS2027000000000I","FRED Leisure and Hospitality Wages and Salaries Employment Cost Index","leisure-hospitality-wages-eci"),
    ("CIS2027200000000I","FRED Accommodation and Food Services Wages and Salaries Employment Cost Index","accommodation-food-services-wages-eci"),
    ("CIS2020000100000I","FRED Management Professional and Related Occupations Wages and Salaries Employment Cost Index","management-professional-occupations-wages-eci"),
    ("CIS2020000110000I","FRED Management Business and Financial Occupations Wages and Salaries Employment Cost Index","management-business-financial-occupations-wages-eci"),
    ("CIS2020000120000I","FRED Professional and Related Occupations Wages and Salaries Employment Cost Index","professional-related-occupations-wages-eci"),
    ("CIS2020000200000I","FRED Sales and Office Occupations Wages and Salaries Employment Cost Index","sales-office-occupations-wages-eci"),
    ("CIS2020000210000I","FRED Sales and Related Occupations Wages and Salaries Employment Cost Index","sales-related-occupations-wages-eci"),
    ("CIS2020000220000I","FRED Office and Administrative Support Occupations Wages and Salaries Employment Cost Index","office-administrative-support-occupations-wages-eci"),
    ("CIS2020000400000I","FRED Natural Resources Construction and Maintenance Occupations Wages and Salaries Employment Cost Index","natural-resources-construction-maintenance-occupations-wages-eci"),
    ("CIS2020000405000I","FRED Construction Extraction Farming Fishing and Forestry Occupations Wages and Salaries Employment Cost Index","construction-extraction-farming-occupations-wages-eci"),
    ("CIS2020000430000I","FRED Installation Maintenance and Repair Occupations Wages and Salaries Employment Cost Index","installation-maintenance-repair-occupations-wages-eci"),
    ("CIS2020000500000I","FRED Production Transportation and Material Moving Occupations Wages and Salaries Employment Cost Index","production-transportation-material-moving-occupations-wages-eci"),
    ("CIS2020000510000I","FRED Production Occupations Wages and Salaries Employment Cost Index","production-occupations-wages-eci"),
    ("CIS2020000520000I","FRED Transportation and Material Moving Occupations Wages and Salaries Employment Cost Index","transportation-material-moving-occupations-wages-eci"),
    ("CIU2020000000510I","FRED Union Workers Wages and Salaries Employment Cost Index","union-workers-wages-eci"),
    ("CIU2020000000520I","FRED Nonunion Workers Wages and Salaries Employment Cost Index","nonunion-workers-wages-eci"),
    ("CIU2020000000210I","FRED Northeast Census Region Wages and Salaries Employment Cost Index","northeast-region-wages-eci"),
    ("CIU2020000000220I","FRED South Census Region Wages and Salaries Employment Cost Index","south-region-wages-eci"),
    ("CIU2020000000230I","FRED Midwest Census Region Wages and Salaries Employment Cost Index","midwest-region-wages-eci"),
    ("CIU2020000000240I","FRED West Census Region Wages and Salaries Employment Cost Index","west-region-wages-eci"),
    ("CIU2020000000225I","FRED South Atlantic Census Division Wages and Salaries Employment Cost Index","south-atlantic-division-wages-eci"),
    ("CIU2020000000227I","FRED West South Central Census Division Wages and Salaries Employment Cost Index","west-south-central-division-wages-eci"),
    ("CIU2020000000234I","FRED West North Central Census Division Wages and Salaries Employment Cost Index","west-north-central-division-wages-eci"),
    ("CIU2020000000249I","FRED Pacific Census Division Wages and Salaries Employment Cost Index","pacific-division-wages-eci"),
]
ECI_CENSUS_WAGE_ANCHORS = {
    "CIU2020000000210I":("Northeast Census Region",41.5,-75.5),
    "CIU2020000000220I":("South Census Region",34.746,-92.289),
    "CIU2020000000230I":("Midwest Census Region",40.0,-89.2),
    "CIU2020000000240I":("West Census Region",39.5,-116.8),
    "CIU2020000000225I":("South Atlantic Census Division",34.5,-80.5),
    "CIU2020000000227I":("West South Central Census Division",32.776,-96.797),
    "CIU2020000000234I":("West North Central Census Division",41.256,-95.934),
    "CIU2020000000249I":("Pacific Census Division",36.7,-119.8),
}
def eci_detail_wage_anchor(series):
    return ECI_CENSUS_WAGE_ANCHORS.get(series,("Federal Reserve Washington DC",38.895,-77.036))

NEWS_AND_TRADING_SOURCES.extend([
    fred_series_source(series,name,"labor","macro",["ECI",keyword,"employment-cost","wage-pressure","inflation"],["earth.fred-eciallciv","earth.fred-eciwag","earth.fred-cpiaucsl"],anchor_label=eci_detail_wage_anchor(series)[0],latitude=eci_detail_wage_anchor(series)[1],longitude=eci_detail_wage_anchor(series)[2],color="#fffbeb")
    for series,name,keyword in ECI_DETAIL_WAGE_SPECS
])

ECI_DETAIL_BENEFIT_SPECS = [
    ("CIS203G000000000I","FRED Goods-Producing Industries Benefits Employment Cost Index","goods-producing-benefits-eci"),
    ("CIS203S000000000I","FRED Service-Providing Industries Benefits Employment Cost Index","service-providing-benefits-eci"),
    ("CIU2033211000000I","FRED Aircraft Manufacturing Benefits Employment Cost Index","aircraft-manufacturing-benefits-eci"),
    ("CIS2030000100000I","FRED Management Professional and Related Occupations Benefits Employment Cost Index","management-professional-occupations-benefits-eci"),
    ("CIS2030000200000I","FRED Sales and Office Occupations Benefits Employment Cost Index","sales-office-occupations-benefits-eci"),
    ("CIS2030000400000I","FRED Natural Resources Construction and Maintenance Occupations Benefits Employment Cost Index","natural-resources-construction-maintenance-occupations-benefits-eci"),
    ("CIS2030000500000I","FRED Production Transportation and Material Moving Occupations Benefits Employment Cost Index","production-transportation-material-moving-occupations-benefits-eci"),
    ("CIU2030000000510I","FRED Union Workers Benefits Employment Cost Index","union-workers-benefits-eci"),
    ("CIU2030000000520I","FRED Nonunion Workers Benefits Employment Cost Index","nonunion-workers-benefits-eci"),
]
NEWS_AND_TRADING_SOURCES.extend([
    fred_series_source(series,name,"labor","macro",["ECI",keyword,"employment-cost","benefits","wage-pressure","inflation"],["earth.fred-eciallciv","earth.fred-eciben","earth.fred-cpiaucsl"],color="#fff7ed")
    for series,name,keyword in ECI_DETAIL_BENEFIT_SPECS
])

ECI_DETAIL_TOTAL_COMP_SPECS = [
    ("CIS201G000000000I","FRED Goods-Producing Industries Total Compensation Employment Cost Index","goods-producing-total-compensation-eci"),
    ("CIS201S000000000I","FRED Service-Providing Industries Total Compensation Employment Cost Index","service-providing-total-compensation-eci"),
    ("CIS2013211000000I","FRED Aircraft Manufacturing Total Compensation Employment Cost Index","aircraft-manufacturing-total-compensation-eci"),
    ("CIS2014000000000I","FRED Trade Transportation and Utilities Total Compensation Employment Cost Index","trade-transportation-utilities-total-compensation-eci"),
    ("CIU2014110000000I","FRED Wholesale Trade Total Compensation Employment Cost Index","wholesale-trade-total-compensation-eci"),
    ("CIS2014120000000I","FRED Retail Trade Total Compensation Employment Cost Index","retail-trade-total-compensation-eci"),
    ("CIS2014300000000I","FRED Transportation and Warehousing Total Compensation Employment Cost Index","transportation-warehousing-total-compensation-eci"),
    ("CIS2014400000000I","FRED Utilities Total Compensation Employment Cost Index","utilities-total-compensation-eci"),
    ("CIS2015100000000I","FRED Information Total Compensation Employment Cost Index","information-total-compensation-eci"),
    ("CIS201520A000000I","FRED Financial Activities Total Compensation Employment Cost Index","financial-activities-total-compensation-eci"),
    ("CIS2015200000000I","FRED Finance and Insurance Total Compensation Employment Cost Index","finance-insurance-total-compensation-eci"),
    ("CIS2015240000000I","FRED Insurance Carriers Total Compensation Employment Cost Index","insurance-carriers-total-compensation-eci"),
    ("CIU2015300000000I","FRED Real Estate and Rental and Leasing Total Compensation Employment Cost Index","real-estate-rental-leasing-total-compensation-eci"),
    ("CIS201540A000000I","FRED Professional and Business Services Total Compensation Employment Cost Index","professional-business-services-total-compensation-eci"),
    ("CIS2015400000000I","FRED Professional Scientific and Technical Services Total Compensation Employment Cost Index","professional-scientific-technical-total-compensation-eci"),
    ("CIS2015600000000I","FRED Administrative and Waste Services Total Compensation Employment Cost Index","administrative-waste-services-total-compensation-eci"),
    ("CIS2016100000000I","FRED Education Services Total Compensation Employment Cost Index","education-services-total-compensation-eci"),
    ("CIS2016200000000I","FRED Health Care and Social Assistance Total Compensation Employment Cost Index","healthcare-social-assistance-total-compensation-eci"),
    ("CIS2016220000000I","FRED Hospitals Total Compensation Employment Cost Index","hospitals-total-compensation-eci"),
    ("CIU2016231000000I","FRED Nursing Care Facilities Total Compensation Employment Cost Index","nursing-care-facilities-total-compensation-eci"),
    ("CIS2017000000000I","FRED Leisure and Hospitality Total Compensation Employment Cost Index","leisure-hospitality-total-compensation-eci"),
    ("CIS2017200000000I","FRED Accommodation and Food Services Total Compensation Employment Cost Index","accommodation-food-services-total-compensation-eci"),
    ("CIS2010000100000I","FRED Management Professional and Related Occupations Total Compensation Employment Cost Index","management-professional-occupations-total-compensation-eci"),
    ("CIS2010000110000I","FRED Management Business and Financial Occupations Total Compensation Employment Cost Index","management-business-financial-occupations-total-compensation-eci"),
    ("CIS2010000120000I","FRED Professional and Related Occupations Total Compensation Employment Cost Index","professional-related-occupations-total-compensation-eci"),
    ("CIS2010000200000I","FRED Sales and Office Occupations Total Compensation Employment Cost Index","sales-office-occupations-total-compensation-eci"),
    ("CIS2010000210000I","FRED Sales and Related Occupations Total Compensation Employment Cost Index","sales-related-occupations-total-compensation-eci"),
    ("CIS2010000220000I","FRED Office and Administrative Support Occupations Total Compensation Employment Cost Index","office-administrative-support-occupations-total-compensation-eci"),
    ("CIS2010000400000I","FRED Natural Resources Construction and Maintenance Occupations Total Compensation Employment Cost Index","natural-resources-construction-maintenance-occupations-total-compensation-eci"),
    ("CIS2010000405000I","FRED Construction Extraction Farming Fishing and Forestry Occupations Total Compensation Employment Cost Index","construction-extraction-farming-occupations-total-compensation-eci"),
    ("CIS2010000430000I","FRED Installation Maintenance and Repair Occupations Total Compensation Employment Cost Index","installation-maintenance-repair-occupations-total-compensation-eci"),
    ("CIS2010000500000I","FRED Production Transportation and Material Moving Occupations Total Compensation Employment Cost Index","production-transportation-material-moving-occupations-total-compensation-eci"),
    ("CIS2010000510000I","FRED Production Occupations Total Compensation Employment Cost Index","production-occupations-total-compensation-eci"),
    ("CIS2010000520000I","FRED Transportation and Material Moving Occupations Total Compensation Employment Cost Index","transportation-material-moving-occupations-total-compensation-eci"),
    ("CIU2010000000510I","FRED Union Workers Total Compensation Employment Cost Index","union-workers-total-compensation-eci"),
    ("CIU2010000000520I","FRED Nonunion Workers Total Compensation Employment Cost Index","nonunion-workers-total-compensation-eci"),
    ("CIU2010000000210I","FRED Northeast Census Region Total Compensation Employment Cost Index","northeast-region-total-compensation-eci"),
    ("CIU2010000000220I","FRED South Census Region Total Compensation Employment Cost Index","south-region-total-compensation-eci"),
    ("CIU2010000000230I","FRED Midwest Census Region Total Compensation Employment Cost Index","midwest-region-total-compensation-eci"),
    ("CIU2010000000240I","FRED West Census Region Total Compensation Employment Cost Index","west-region-total-compensation-eci"),
    ("CIU2010000000225I","FRED South Atlantic Census Division Total Compensation Employment Cost Index","south-atlantic-division-total-compensation-eci"),
    ("CIU2010000000227I","FRED West South Central Census Division Total Compensation Employment Cost Index","west-south-central-division-total-compensation-eci"),
    ("CIU2010000000234I","FRED West North Central Census Division Total Compensation Employment Cost Index","west-north-central-division-total-compensation-eci"),
    ("CIU2010000000249I","FRED Pacific Census Division Total Compensation Employment Cost Index","pacific-division-total-compensation-eci"),
]
ECI_CENSUS_TOTAL_COMP_ANCHORS = {
    "CIU2010000000210I":("Northeast Census Region",41.5,-75.5),
    "CIU2010000000220I":("South Census Region",34.746,-92.289),
    "CIU2010000000230I":("Midwest Census Region",40.0,-89.2),
    "CIU2010000000240I":("West Census Region",39.5,-116.8),
    "CIU2010000000225I":("South Atlantic Census Division",34.5,-80.5),
    "CIU2010000000227I":("West South Central Census Division",32.776,-96.797),
    "CIU2010000000234I":("West North Central Census Division",41.256,-95.934),
    "CIU2010000000249I":("Pacific Census Division",36.7,-119.8),
}
def eci_detail_total_comp_anchor(series):
    return ECI_CENSUS_TOTAL_COMP_ANCHORS.get(series,("Federal Reserve Washington DC",38.895,-77.036))

NEWS_AND_TRADING_SOURCES.extend([
    fred_series_source(series,name,"labor","macro",["ECI",keyword,"employment-cost","total-compensation","wage-pressure","inflation"],["earth.fred-eciallciv","earth.fred-eciwag","earth.fred-cpiaucsl"],anchor_label=eci_detail_total_comp_anchor(series)[0],latitude=eci_detail_total_comp_anchor(series)[1],longitude=eci_detail_total_comp_anchor(series)[2],color="#fef3c7")
    for series,name,keyword in ECI_DETAIL_TOTAL_COMP_SPECS
])

ECI_GOVERNMENT_SPECS = [
    ("ECIGVTWAG","FRED State and Local Government Wages and Salaries Employment Cost Index","government-wages-eci"),
    ("ECIGVTBEN","FRED State and Local Government Benefits Employment Cost Index","government-benefits-eci"),
    ("CIS3029200000000I","FRED State and Local Government Public Administration Wages and Salaries Employment Cost Index","government-public-administration-wages-eci"),
    ("CIS3026110000000I","FRED State and Local Government Elementary and Secondary Schools Wages and Salaries Employment Cost Index","government-elementary-secondary-schools-wages-eci"),
    ("CIS3026105000000I","FRED State and Local Government Schools Wages and Salaries Employment Cost Index","government-schools-wages-eci"),
    ("CIS3026220000000I","FRED State and Local Government Hospitals Wages and Salaries Employment Cost Index","government-hospitals-wages-eci"),
    ("CIS3026100000000I","FRED State and Local Government Education Services Wages and Salaries Employment Cost Index","government-education-services-wages-eci"),
    ("CIS3026000000000I","FRED State and Local Government Education and Health Services Wages and Salaries Employment Cost Index","government-education-health-services-wages-eci"),
    ("CIS3026200000000I","FRED State and Local Government Health Care and Social Assistance Wages and Salaries Employment Cost Index","government-healthcare-social-assistance-wages-eci"),
    ("CIU3020000300000I","FRED State and Local Government Service Occupations Wages and Salaries Employment Cost Index","government-service-occupations-wages-eci"),
    ("CIU3020000120000I","FRED State and Local Government Professional and Related Occupations Wages and Salaries Employment Cost Index","government-professional-related-occupations-wages-eci"),
    ("CIU3020000200000I","FRED State and Local Government Sales and Office Occupations Wages and Salaries Employment Cost Index","government-sales-office-occupations-wages-eci"),
    ("CIU3020000100000I","FRED State and Local Government Management Professional and Related Occupations Wages and Salaries Employment Cost Index","government-management-professional-occupations-wages-eci"),
    ("CIU3020000220000I","FRED State and Local Government Office and Administrative Support Occupations Wages and Salaries Employment Cost Index","government-office-administrative-support-occupations-wages-eci"),
    ("CIU3010000000000I","FRED State and Local Government Total Compensation Employment Cost Index","government-total-compensation-eci"),
    ("CIS3019200000000I","FRED State and Local Government Public Administration Total Compensation Employment Cost Index","government-public-administration-total-compensation-eci"),
    ("CIS3016110000000I","FRED State and Local Government Elementary and Secondary Schools Total Compensation Employment Cost Index","government-elementary-secondary-schools-total-compensation-eci"),
    ("CIS3016105000000I","FRED State and Local Government Schools Total Compensation Employment Cost Index","government-schools-total-compensation-eci"),
    ("CIS3016220000000I","FRED State and Local Government Hospitals Total Compensation Employment Cost Index","government-hospitals-total-compensation-eci"),
    ("CIS3016100000000I","FRED State and Local Government Education Services Total Compensation Employment Cost Index","government-education-services-total-compensation-eci"),
    ("CIS3016000000000I","FRED State and Local Government Education and Health Services Total Compensation Employment Cost Index","government-education-health-services-total-compensation-eci"),
    ("CIS3016200000000I","FRED State and Local Government Health Care and Social Assistance Total Compensation Employment Cost Index","government-healthcare-social-assistance-total-compensation-eci"),
    ("CIU3010000300000I","FRED State and Local Government Service Occupations Total Compensation Employment Cost Index","government-service-occupations-total-compensation-eci"),
    ("CIU3010000120000I","FRED State and Local Government Professional and Related Occupations Total Compensation Employment Cost Index","government-professional-related-occupations-total-compensation-eci"),
    ("CIU3010000200000I","FRED State and Local Government Sales and Office Occupations Total Compensation Employment Cost Index","government-sales-office-occupations-total-compensation-eci"),
    ("CIU3010000100000I","FRED State and Local Government Management Professional and Related Occupations Total Compensation Employment Cost Index","government-management-professional-occupations-total-compensation-eci"),
    ("CIU3010000220000I","FRED State and Local Government Office and Administrative Support Occupations Total Compensation Employment Cost Index","government-office-administrative-support-occupations-total-compensation-eci"),
]
NEWS_AND_TRADING_SOURCES.extend([
    fred_series_source(series,name,"labor","macro",["ECI",keyword,"employment-cost","government-wages","wage-pressure","inflation"],["earth.fred-eciallciv","earth.fred-usgovt","earth.fred-cpiaucsl"],color="#fef9c3")
    for series,name,keyword in ECI_GOVERNMENT_SPECS
])

REGIONAL_DEPTH_NEWS_SOURCES = [
    rss_news_source("earth.dw-world-news", "DW World News", "Deutsche Welle world headlines geocoded from explicit place mentions for European-perspective geopolitical and macro risk coverage.", "https://rss.dw.com/rdf/rss-en-world", "intelligence", "Berlin media center", 52.520, 13.405, "world-news", "macro-political-risk", ["world-news", "Europe", "geopolitics"], ["earth.bbc-world-news", "earth.gdelt-global-news-events"]),
    rss_news_source("earth.dw-business-news", "DW Business News", "Deutsche Welle business, trade, energy, labor, technology, and market headlines correlated with European macro exposure.", "https://rss.dw.com/rdf/rss-en-bus", "economic", "Berlin financial media center", 52.520, 13.405, "business-news", "multi-asset", ["business", "Europe", "trade", "energy"], ["earth.ecb-press", "earth.google-news-europe-markets"]),
    rss_news_source("earth.g1-brazil-news", "G1 Brazil News", "Globo G1 Brazil headlines in Portuguese with transparent location inference for Latin American macro, commodity, and political-risk coverage.", "https://g1.globo.com/rss/g1/", "intelligence", "Sao Paulo media center", -23.550, -46.633, "world-news", "macro-political-risk", ["Brazil", "Latin-America", "commodities"], ["earth.google-news-latin-america-commodities", "earth.cftc-soybeans-positioning"]),
    rss_news_source("earth.g1-brazil-economy-news", "G1 Brazil Economy News", "Globo G1 economy headlines covering Brazilian inflation, rates, energy, agriculture, labor, and market catalysts.", "https://g1.globo.com/rss/g1/economia/", "economic", "Sao Paulo financial center", -23.550, -46.633, "business-news", "multi-asset", ["Brazil", "economy", "agriculture", "energy"], ["earth.fred-dexbzus", "earth.cftc-soybeans-positioning"]),
    rss_news_source("earth.clarin-argentina-news", "Clarin Argentina Latest News", "Clarin latest Argentina headlines in Spanish with transparent location inference for South American macro and political-risk coverage.", "https://www.clarin.com/rss/lo-ultimo/", "intelligence", "Buenos Aires media center", -34.603, -58.381, "world-news", "macro-political-risk", ["Argentina", "Latin-America", "geopolitics"], ["earth.google-news-latin-america-commodities", "earth.g1-brazil-news"]),
    rss_news_source("earth.clarin-argentina-economy-news", "Clarin Argentina Economy News", "Clarin economy headlines covering Argentine inflation, currency, energy, agriculture, labor, and market catalysts.", "https://www.clarin.com/rss/economia/", "economic", "Buenos Aires financial center", -34.603, -58.381, "business-news", "multi-asset", ["Argentina", "inflation", "agriculture", "energy"], ["earth.google-news-latin-america-commodities", "earth.cftc-soybeans-positioning"]),
    rss_news_source("earth.arab-news-world", "Arab News World and Middle East", "Arab News regional and international headlines geocoded from explicit place mentions for Middle East energy, shipping, and geopolitical-risk coverage.", "https://www.arabnews.com/rss.xml", "intelligence", "Riyadh media center", 24.713, 46.675, "world-news", "macro-political-risk", ["Middle-East", "energy", "geopolitics","shipping"], ["earth.google-news-middle-east-energy", "earth.keylevels-brent-crude"], headers={"user-agent": "Mozilla/5.0"}),
    rss_news_source("earth.channelnewsasia-world", "Channel NewsAsia World", "Channel NewsAsia world headlines geocoded from explicit place mentions for Southeast Asian and Asia-Pacific macro/political coverage.", "https://www.channelnewsasia.com/rssfeeds/8395884", "intelligence", "Singapore media center", 1.352, 103.820, "world-news", "macro-political-risk", ["Asia-Pacific", "Singapore", "geopolitics"], ["earth.google-news-asia-pacific-markets", "earth.adsb-singapore-cargo-traffic"]),
    rss_news_source("earth.channelnewsasia-business", "Channel NewsAsia Business", "Channel NewsAsia business headlines covering Asian markets, trade, technology, energy, shipping, and supply chains.", "https://www.channelnewsasia.com/rssfeeds/8395954", "economic", "Singapore financial center", 1.352, 103.820, "business-news", "multi-asset", ["Asia-Pacific", "business", "trade", "shipping"], ["earth.google-news-asia-pacific-markets", "earth.hellenic-shipping-news"]),
    rss_news_source("earth.bangkok-post-business", "Bangkok Post Business News", "Bangkok Post business headlines covering Thai and Southeast Asian markets, tourism, energy, trade, and supply chains.", "https://www.bangkokpost.com/rss/data/business.xml", "economic", "Bangkok financial center", 13.756, 100.501, "business-news", "multi-asset", ["Thailand", "Asia-Pacific", "trade", "tourism"], ["earth.channelnewsasia-business", "earth.google-news-asia-pacific-markets"]),
    rss_news_source("earth.vanguard-nigeria-news", "Vanguard Nigeria News", "Vanguard Nigeria headlines with transparent location inference for West African political, energy, commodity, and macro-risk coverage.", "https://www.vanguardngr.com/feed/", "intelligence", "Lagos media center", 6.524, 3.379, "world-news", "macro-political-risk", ["Nigeria", "Africa", "energy", "geopolitics"], ["earth.google-news-africa-markets", "earth.keylevels-brent-crude"]),
    rss_news_source("earth.el-pais-english-news", "El Pais English News", "El Pais English Spain and international headlines geocoded from explicit place mentions for European and Latin American macro/political coverage.", "https://feeds.elpais.com/mrss-s/pages/ep/site/english.elpais.com/portada", "intelligence", "Madrid media center", 40.416, -3.703, "world-news", "macro-political-risk", ["Spain", "Europe", "Latin-America"], ["earth.ecb-press", "earth.clarin-argentina-news"]),
    rss_news_source("earth.ansa-italy-news", "ANSA Italy News", "ANSA Italy and international headlines with transparent location inference for Italian and European macro/political coverage.", "https://www.ansa.it/sito/ansait_rss.xml", "intelligence", "Rome media center", 41.902, 12.496, "world-news", "macro-political-risk", ["Italy", "Europe", "geopolitics"], ["earth.ecb-press", "earth.euronews-world-news"]),
]
NEWS_AND_TRADING_SOURCES.extend(REGIONAL_DEPTH_NEWS_SOURCES)



TREASURY_AUCTION_SOURCES = [
    treasury_auctions_source("earth.treasury-bill-auctions", "US Treasury Bill Auctions", "bill", "security_type:eq:Bill", ["Treasury-bills", "money-markets", "interest-rates", "auctions"], ["earth.treasury-yield-curve", "earth.fred-sofr", "earth.cftc-fedfunds-positioning"], "#fef08a"),
    treasury_auctions_source("earth.treasury-note-auctions", "US Treasury Note Auctions", "note", "security_type:eq:Note,inflation_index_security:eq:No,floating_rate:eq:No", ["Treasury-notes", "interest-rates", "auctions", "duration"], ["earth.treasury-yield-curve", "earth.cftc-treasury-10y-positioning", "earth.options-treasury-tlt"]),
    treasury_auctions_source("earth.treasury-bond-auctions", "US Treasury Bond Auctions", "bond", "security_type:eq:Bond,inflation_index_security:eq:No", ["Treasury-bonds", "long-end-rates", "auctions", "duration"], ["earth.treasury-yield-curve", "earth.cftc-treasury-bond-positioning", "earth.options-treasury-tlt"]),
    treasury_auctions_source("earth.treasury-tips-auctions", "US Treasury TIPS Auctions", "inflation-protected", "inflation_index_security:eq:Yes", ["TIPS", "inflation", "real-yields", "auctions"], ["earth.treasury-yield-curve", "earth.fred-cpiaucsl", "earth.fred-dgs10"], "#fdba74"),
    treasury_auctions_source("earth.treasury-frn-auctions", "US Treasury FRN Auctions", "floating-rate", "floating_rate:eq:Yes", ["floating-rate-notes", "money-markets", "interest-rates", "auctions"], ["earth.treasury-yield-curve", "earth.fred-sofr", "earth.cftc-sofr-positioning"], "#bae6fd"),
]
NEWS_AND_TRADING_SOURCES.extend(TREASURY_AUCTION_SOURCES)


SEC_CURRENT_FILINGS_SOURCES = [
    sec_current_filings_source("earth.sec-current-8k-events", "SEC Current 8-K Material Events", "8-K", "Near-real-time SEC EDGAR current 8-K material-event filings across all reporting companies, including item classifications for earnings, material agreements, leadership changes, equity issuance, Regulation FD, and other corporate catalysts.", ["SEC", "8-K", "material-events", "earnings", "corporate-actions"], ["earth.sec-press-releases", "earth.options-sp500-spy", "earth.gdelt-global-news-events"]),
    sec_current_filings_source("earth.sec-current-form4-insiders", "SEC Current Form 4 Insider Transactions", "4", "Near-real-time SEC EDGAR Form 4 insider transaction filings across reporting companies for insider-trading and ownership-change correlation.", ["SEC", "Form-4", "insider-trading", "ownership"], ["earth.sec-current-8k-events", "earth.options-sp500-spy"], 300000, "#f0abfc"),
    sec_current_filings_source("earth.sec-current-10q-results", "SEC Current 10-Q Quarterly Reports", "10-Q", "Near-real-time SEC EDGAR quarterly-report filings across reporting companies for earnings and corporate-results correlation.", ["SEC", "10-Q", "earnings", "quarterly-results"], ["earth.sec-current-8k-events", "earth.options-sp500-spy"], 900000, "#c4b5fd"),
    sec_current_filings_source("earth.sec-current-10k-results", "SEC Current 10-K Annual Reports", "10-K", "Near-real-time SEC EDGAR annual-report filings across reporting companies for earnings, risk-factor, and corporate-results correlation.", ["SEC", "10-K", "earnings", "annual-results"], ["earth.sec-current-10q-results", "earth.options-sp500-spy"], 900000, "#a78bfa"),
    sec_current_filings_source("earth.sec-current-13d-activist", "SEC Current 13D Activist Ownership", "SC 13D", "Near-real-time SEC EDGAR Schedule 13D beneficial-ownership filings for activist, control, and large-holder event correlation.", ["SEC", "13D", "activist-investors", "ownership"], ["earth.sec-current-8k-events", "earth.gdelt-global-news-events"], 900000, "#fb7185"),
    sec_current_filings_source("earth.sec-current-s1-registrations", "SEC Current S-1 Registration Filings", "S-1", "Near-real-time SEC EDGAR S-1 registration statements for IPO, listing, and capital-markets pipeline correlation.", ["SEC", "S-1", "IPO", "capital-markets"], ["earth.sec-current-8k-events", "earth.options-sp500-spy"], 900000, "#93c5fd"),
    sec_current_filings_source("earth.sec-current-13f-institutional", "SEC Current 13F Institutional Holdings", "13F-HR", "Near-real-time SEC EDGAR 13F-HR institutional investment-manager holdings reports for large-holder positioning, smart-money flow, and equity-ownership correlation.", ["SEC", "13F", "institutional-ownership", "positioning"], ["earth.sec-current-form4-insiders", "earth.options-sp500-spy"], 1800000, "#c084fc"),
    sec_current_filings_source("earth.sec-current-def14a-proxies", "SEC Current DEF 14A Proxy Statements", "DEF 14A", "Near-real-time SEC EDGAR definitive proxy statements for governance, executive-compensation, shareholder-vote, activist, and corporate-event correlation.", ["SEC", "proxy", "governance", "shareholder-votes"], ["earth.sec-current-13d-activist", "earth.sec-current-8k-events"], 900000, "#a78bfa"),
    sec_current_filings_source("earth.sec-current-nt10q-late-filings", "SEC NT 10-Q Late Filing Notifications", "NT 10-Q", "Near-real-time SEC EDGAR NT 10-Q 12b-25 late-filing notifications — among the most material disclosures a company can make, frequently carrying control-weakness and investigation admissions (NVDA 2026-12-04 reference case).", ["SEC", "NT-10-Q", "12b-25", "late-filing", "material-weakness"], ["earth.sec-current-8k-events", "earth.sec-edgar-latest-filings"], 900000, "#ef4444", accepted_forms=["NT 10-Q", "NT 10-Q/A"]),
    sec_current_filings_source("earth.sec-current-nt10k-late-filings", "SEC NT 10-K Late Filing Notifications", "NT 10-K", "Near-real-time SEC EDGAR NT 10-K 12b-25 late-filing notifications for annual-report delays carrying control-weakness, restatement, and investigation risk.", ["SEC", "NT-10-K", "12b-25", "late-filing", "material-weakness"], ["earth.sec-current-nt10q-late-filings", "earth.sec-edgar-latest-filings"], 900000, "#ef4444", accepted_forms=["NT 10-K", "NT 10-K/A"]),
    sec_current_filings_source("earth.sec-current-s3-shelf", "SEC Current S-3 Shelf Registrations", "S-3", "Near-real-time SEC EDGAR S-3 shelf-registration filings for equity-offering supply, capital-markets access, dilution, and issuance-pipeline correlation.", ["SEC", "S-3", "shelf-offering", "equity-supply"], ["earth.sec-current-s1-registrations", "earth.sec-current-8k-events"], 900000, "#818cf8", accepted_forms=["S-3", "S-3ASR", "S-3ASR/A"]),
    sec_current_filings_source("earth.sec-current-f1-foreign-ipo", "SEC Current F-1 Foreign IPO Filings", "F-1", "Near-real-time SEC EDGAR F-1 foreign-private-issuer registration statements for cross-border IPO, listing, ADR, and capital-markets pipeline correlation.", ["SEC", "F-1", "foreign-IPO", "ADR", "capital-markets"], ["earth.sec-current-s1-registrations", "earth.google-news-world-markets"], 900000, "#60a5fa"),
    sec_current_filings_source("earth.sec-current-6k-foreign", "SEC Current 6-K Foreign Issuer Reports", "6-K", "Near-real-time SEC EDGAR Form 6-K foreign-private-issuer reports for overseas corporate events, earnings, ADR catalysts, and cross-border market correlation.", ["SEC", "6-K", "foreign-issuers", "ADR", "global-equities"], ["earth.sec-current-8k-events", "earth.google-news-world-markets"], 300000, "#38bdf8"),
    sec_current_filings_source("earth.sec-current-20f-foreign-annual", "SEC Current 20-F Foreign Annual Reports", "20-F", "Near-real-time SEC EDGAR Form 20-F foreign-private-issuer annual reports for overseas earnings, risk-factor, ADR, and cross-border equity correlation.", ["SEC", "20-F", "foreign-annual-report", "ADR"], ["earth.sec-current-6k-foreign", "earth.sec-current-10k-results"], 1800000, "#7dd3fc"),
    sec_current_filings_source("earth.sec-current-8k-amendments", "SEC Current 8-K Amendments", "8-K/A", "Near-real-time SEC EDGAR amended 8-K filings for corrections, follow-up material events, updated earnings, and corporate-event revision correlation.", ["SEC", "8-K", "amendments", "material-events"], ["earth.sec-current-8k-events", "earth.sec-current-10q-results"], 900000, "#f0abfc"),
    sec_current_filings_source("earth.sec-current-10q-amendments", "SEC Current 10-Q Amendments", "10-Q/A", "Near-real-time SEC EDGAR amended quarterly reports for earnings restatement, correction, accounting-quality, and corporate-results revision correlation.", ["SEC", "10-Q", "amendments", "restatements"], ["earth.sec-current-10q-results", "earth.sec-current-8k-amendments"], 1800000, "#d8b4fe"),
    sec_current_filings_source("earth.sec-current-10k-amendments", "SEC Current 10-K Amendments", "10-K/A", "Near-real-time SEC EDGAR amended annual reports for earnings restatement, correction, accounting-quality, and corporate-results revision correlation.", ["SEC", "10-K", "amendments", "restatements"], ["earth.sec-current-10k-results", "earth.sec-current-8k-amendments"], 1800000, "#c4b5fd"),
    sec_current_filings_source("earth.sec-current-s4-mergers", "SEC Current S-4 Merger Registrations", "S-4", "Near-real-time SEC EDGAR S-4 merger and exchange-offer registration filings for acquisition completion, merger-arbitrage, dilution, and corporate-action correlation.", ["SEC", "S-4", "mergers", "acquisitions"], ["earth.sec-current-8k-events", "earth.sec-current-s1-registrations"], 1800000, "#818cf8"),
    sec_current_filings_source("earth.sec-current-tender-offers", "SEC Current Tender Offers", "SC TO", "Near-real-time SEC EDGAR issuer and third-party tender-offer filings for control events, buybacks, merger arbitrage, and corporate-action correlation.", ["SEC", "tender-offer", "buybacks", "corporate-actions"], ["earth.sec-current-s4-mergers", "earth.sec-current-13d-activist"], 1800000, "#fb7185", query_type="SC TO", accepted_forms=["SC TO-I", "SC TO-I/A", "SC TO-T", "SC TO-T/A"]),
    sec_current_filings_source("earth.sec-current-target-responses", "SEC Current Tender Offer Target Responses", "SC 14D9", "Near-real-time SEC EDGAR Schedule 14D-9 target-company response filings for board recommendations, takeover defense, and merger-arbitrage correlation.", ["SEC", "14D9", "takeover-defense", "mergers"], ["earth.sec-current-tender-offers", "earth.sec-current-13d-activist"], 1800000, "#f472b6"),
    sec_current_filings_source("earth.sec-current-fund-485bpos", "SEC Current 485BPOS Fund Filings", "485BPOS", "Near-real-time SEC EDGAR post-effective fund registration amendments for mutual-fund, ETF, fee, distribution, and investment-product launch correlation.", ["SEC", "485BPOS", "mutual-funds", "ETFs"], ["earth.sec-current-n1a-fund-registrations", "earth.options-sp500-spy"], 1800000, "#c084fc"),
    sec_current_filings_source("earth.sec-current-n1a-fund-registrations", "SEC Current N-1A Fund Registrations", "N-1A", "Near-real-time SEC EDGAR mutual-fund and open-end ETF registration filings for investment-product launches, asset-management supply, and ETF correlation.", ["SEC", "N-1A", "mutual-funds", "ETFs"], ["earth.sec-current-fund-485bpos", "earth.options-sp500-spy"], 1800000, "#a78bfa"),
    sec_current_filings_source("earth.sec-current-rega-offerings", "SEC Current Regulation A Offerings", "1-A", "Near-real-time SEC EDGAR Regulation A offering circulars for emerging-company capital formation, retail crowdfunding, and small-cap supply correlation.", ["SEC", "Regulation-A", "capital-formation", "crowdfunding"], ["earth.sec-current-s1-registrations", "earth.sec-current-rega-reports"], 3600000, "#34d399"),
    sec_current_filings_source("earth.sec-current-rega-reports", "SEC Current Regulation A Reports", "1-U", "Near-real-time SEC EDGAR Regulation A current reports for emerging-company disclosures, capital-formation events, and small-cap corporate-risk correlation.", ["SEC", "Regulation-A", "current-reports", "crowdfunding"], ["earth.sec-current-rega-offerings", "earth.sec-current-8k-events"], 3600000, "#6ee7b7"),
    sec_current_filings_source("earth.sec-current-formd-private", "SEC Current Form D Private Placements", "D", "Near-real-time SEC EDGAR Form D private-placement notices for venture capital, private-equity, hedge-fund, real-estate, and exempt-securities fundraising correlation.", ["SEC", "Form-D", "private-placements", "venture-capital"], ["earth.sec-current-s1-registrations", "earth.sec-current-13f-institutional"], 3600000, "#2dd4bf"),
    sec_current_filings_source("earth.sec-current-formc-crowdfunding", "SEC Current Form C Crowdfunding", "C", "Near-real-time SEC EDGAR Form C crowdfunding offerings for startup capital formation, retail investment, and emerging-company funding correlation.", ["SEC", "Form-C", "crowdfunding", "startups"], ["earth.sec-current-formd-private", "earth.sec-current-rega-offerings"], 3600000, "#5eead4"),
    sec_current_filings_source("earth.sec-current-municipal-advisors", "SEC Current Municipal Advisor Registrations", "MA", "Near-real-time SEC EDGAR municipal-advisor registration filings for public-finance, municipal-bond, infrastructure-finance, and regulatory correlation.", ["SEC", "municipal-advisors", "municipal-bonds", "public-finance"], ["earth.treasury-yield-curve", "earth.fred-dgs10"], 7200000, "#fbbf24"),
    sec_current_filings_source("earth.sec-current-n2-closedend-funds", "SEC Current N-2 Closed-End Fund Filings", "N-2", "Near-real-time SEC EDGAR closed-end fund registration filings for investment-product supply, income funds, leverage, discounts, and asset-management correlation.", ["SEC", "N-2", "closed-end-funds", "asset-management"], ["earth.sec-current-n1a-fund-registrations", "earth.sec-current-fund-485bpos"], 3600000, "#a5b4fc"),
    sec_current_filings_source("earth.sec-current-investment-company-applications", "SEC Current Investment Company Applications", "40-APP", "Near-real-time SEC EDGAR Investment Company Act exemptive applications for fund-structure, ETF, asset-management, and regulatory-policy correlation.", ["SEC", "40-APP", "fund-regulation", "asset-management"], ["earth.sec-current-n2-closedend-funds", "earth.sec-current-n1a-fund-registrations"], 7200000, "#818cf8"),
    sec_current_filings_source("earth.sec-current-s1-amendments", "SEC Current S-1 IPO Amendments", "S-1/A", "Near-real-time SEC EDGAR amended S-1 registration statements for IPO pricing, disclosure updates, listing progress, and capital-markets pipeline correlation.", ["SEC", "S-1", "IPO-amendments", "capital-markets"], ["earth.sec-current-s1-registrations", "earth.sec-current-f1-amendments"], 1800000, "#93c5fd"),
    sec_current_filings_source("earth.sec-current-f1-amendments", "SEC Current F-1 Foreign IPO Amendments", "F-1/A", "Near-real-time SEC EDGAR amended F-1 foreign-private-issuer registration statements for cross-border IPO pricing, disclosure updates, ADR listings, and capital-markets correlation.", ["SEC", "F-1", "foreign-IPO-amendments", "ADR"], ["earth.sec-current-f1-foreign-ipo", "earth.sec-current-s1-amendments"], 1800000, "#60a5fa"),
    sec_current_filings_source("earth.sec-current-s3-amendments", "SEC Current S-3 Shelf Amendments", "S-3/A", "Near-real-time SEC EDGAR amended S-3 shelf registrations for equity-offering supply, capital-markets access, dilution, and issuance-pipeline revision correlation.", ["SEC", "S-3", "shelf-amendments", "equity-supply"], ["earth.sec-current-s3-shelf", "earth.sec-current-s1-amendments"], 1800000, "#818cf8"),
    sec_current_filings_source("earth.sec-current-424b5-offering-supplements", "SEC Current 424B5 Offering Supplements", "424B5", "Near-real-time SEC EDGAR prospectus supplements for follow-on offerings, at-the-market issuance, debt/equity supply, dilution, and capital-markets execution correlation.", ["SEC", "424B5", "follow-on-offerings", "capital-raises"], ["earth.sec-current-s3-shelf", "earth.sec-current-s1-registrations"], 1800000, "#fbbf24"),
    sec_current_filings_source("earth.sec-current-posam-effective-amendments", "SEC Current POS AM Registration Amendments", "POS AM", "Near-real-time SEC EDGAR post-effective registration amendments for offering updates, registration withdrawals, capital-markets execution, and corporate-finance correlation.", ["SEC", "POS-AM", "registration-amendments", "offerings"], ["earth.sec-current-424b5-offering-supplements", "earth.sec-current-s1-amendments"], 1800000, "#f59e0b"),
    sec_current_filings_source("earth.sec-current-proxy-additional-materials", "SEC Current Additional Proxy Materials", "DEFA14A", "Near-real-time SEC EDGAR additional definitive proxy soliciting materials for shareholder votes, activist campaigns, merger approval, governance, and corporate-event correlation.", ["SEC", "DEFA14A", "proxy-materials", "shareholder-votes"], ["earth.sec-current-def14a-proxies", "earth.sec-current-target-responses"], 1800000, "#c084fc"),
    sec_current_filings_source("earth.sec-current-nonmanagement-proxy-materials", "SEC Current Non-Management Proxy Materials", "DFAN14A", "Near-real-time SEC EDGAR non-management proxy soliciting materials for activist campaigns, shareholder proposals, board contests, and governance-event correlation.", ["SEC", "DFAN14A", "activist-investors", "proxy-contests"], ["earth.sec-current-13d-activist", "earth.sec-current-proxy-additional-materials"], 1800000, "#fb7185"),
    sec_current_filings_source("earth.sec-current-form25-delisting", "SEC Current Form 25 Delisting Notices", "25", "Near-real-time SEC EDGAR Form 25 exchange delisting and deregistration notices for trading-halt, index-removal, liquidity, and corporate-action correlation.", ["SEC", "Form-25", "delisting", "corporate-actions"], ["earth.sec-current-8k-events", "earth.sec-current-form15-deregistration"], 3600000, "#f87171", accepted_forms=["25", "25/A", "25-NSE", "25-NSE/A"]),
    sec_current_filings_source("earth.sec-current-form15-deregistration", "SEC Current Form 15 Deregistration Filings", "15-12G", "Near-real-time SEC EDGAR Form 15 deregistration filings for reporting termination, liquidity deterioration, going-private, dark-company, and corporate-action correlation.", ["SEC", "Form-15", "deregistration", "going-private"], ["earth.sec-current-form25-delisting", "earth.sec-current-tender-offers"], 3600000, "#ef4444"),
    sec_current_filings_source("earth.sec-current-20fr12b-foreign-registrations", "SEC Current 20-F Foreign Registrations", "20FR12B", "Near-real-time SEC EDGAR Form 20-F foreign-private-issuer registration filings for ADR listings, cross-border listings, exchange access, and international-equity correlation.", ["SEC", "20-F", "foreign-registrations", "ADR"], ["earth.sec-current-f1-foreign-ipo", "earth.sec-current-20f-foreign-annual"], 3600000, "#7dd3fc"),
    sec_current_filings_source("earth.sec-current-8k12b-registrations", "SEC Current 8-K Registration Successions", "8-K12B", "Near-real-time SEC EDGAR Form 8-K12B registration succession filings for corporate reorganizations, successor issuers, listing continuity, and corporate-action correlation.", ["SEC", "8-K12B", "successor-issuers", "reorganizations"], ["earth.sec-current-8k-events", "earth.sec-current-s4-mergers"], 3600000, "#c4b5fd"),
    sec_current_filings_source("earth.sec-current-revised-proxy-materials", "SEC Current Revised Preliminary Proxies", "PRER14A", "Near-real-time SEC EDGAR revised preliminary proxy statements for merger terms, shareholder votes, governance changes, and corporate-event revision correlation.", ["SEC", "PRER14A", "proxy-revisions", "mergers"], ["earth.sec-current-proxy-additional-materials", "earth.sec-current-def14a-proxies"], 3600000, "#a78bfa"),
    sec_current_filings_source("earth.sec-current-annual-shareholder-reports", "SEC Current Annual Shareholder Reports", "ARS", "Near-real-time SEC EDGAR annual reports to security holders for company performance, governance, capital allocation, and investor-communication correlation.", ["SEC", "ARS", "annual-reports", "shareholder-communications"], ["earth.sec-current-10k-results", "earth.sec-current-def14a-proxies"], 3600000, "#d8b4fe"),
]
NEWS_AND_TRADING_SOURCES.extend(SEC_CURRENT_FILINGS_SOURCES)


EIA_WPSR_SOURCES = [
    eia_wpsr_source("earth.eia-weekly-petroleum-balance", "EIA Weekly Petroleum Balance", 1, "Weekly EIA petroleum balance covering crude, SPR, gasoline, distillate and total inventories plus domestic production, crude supply, other supply, trade, adjustments, and products supplied with week/year comparisons.", "Cushing Oklahoma energy hub", 35.985, -96.767, ["oil", "inventories", "SPR", "energy", "commodities"], ["earth.keylevels-wti-crude", "earth.cftc-wti-crude-positioning", "earth.options-crude-uso"], "million barrels", "inventory-stock", 60),
    eia_wpsr_source("earth.eia-weekly-refinery-activity", "EIA Weekly Refinery Activity", 2, "Weekly EIA refinery inputs, gross inputs, operable capacity, and utilization by US PADD region for crude/refined-product supply correlation.", "Gulf Coast refining hub", 29.760, -95.363, ["refining", "crude-oil", "gasoline", "distillate", "energy"], ["earth.keylevels-wti-crude", "earth.options-energy-xle", "earth.eia-weekly-petroleum-balance"], "thousand barrels per day", "refinery-flow", 70),
    eia_wpsr_source("earth.eia-weekly-gasoline-production", "EIA Weekly Gasoline Production", 3, "Weekly EIA motor gasoline refinery/net production by US PADD region and gasoline type for fuel-supply trading correlation.", "Gulf Coast refining hub", 29.760, -95.363, ["gasoline", "refining", "fuel", "energy"], ["earth.eia-weekly-refinery-activity", "earth.eia-weekly-gasoline-stocks"], "thousand barrels per day", "production-flow", 45),
    eia_wpsr_source("earth.eia-weekly-crude-stocks", "EIA Weekly Crude Oil Stocks", 4, "Weekly EIA commercial, SPR, Cushing, and PADD-level crude-oil stocks with week/week and year/year inventory changes.", "Cushing Oklahoma energy hub", 35.985, -96.767, ["crude-oil", "inventories", "Cushing", "energy"], ["earth.keylevels-wti-crude", "earth.cftc-combined-wti-positioning", "earth.options-crude-uso"], "million barrels", "inventory-stock", 25),
    eia_wpsr_source("earth.eia-weekly-gasoline-stocks", "EIA Weekly Gasoline Stocks", 5, "Weekly EIA motor gasoline inventories by US PADD region and gasoline type for refined-product supply/demand correlation.", "New York Harbor refined-products hub", 40.706, -74.011, ["gasoline", "inventories", "fuel", "energy"], ["earth.eia-weekly-gasoline-production", "earth.options-energy-xle"], "million barrels", "inventory-stock", 40),
    eia_wpsr_source("earth.eia-weekly-distillate-stocks", "EIA Weekly Distillate Fuel Stocks", 6, "Weekly EIA distillate fuel-oil inventories by US PADD region and sulfur category for diesel/heating-oil supply correlation.", "New York Harbor refined-products hub", 40.706, -74.011, ["distillate", "diesel", "heating-oil", "inventories", "energy"], ["earth.keylevels-wti-crude", "earth.eia-weekly-refinery-activity"], "million barrels", "inventory-stock", 40),
    eia_wpsr_source("earth.eia-weekly-petroleum-trade", "EIA Weekly Petroleum Trade Flows", 7, "Weekly EIA petroleum/crude import, export, and net-import flow estimates by product and US PADD region for seaborne energy-trading correlation.", "Houston energy trading hub", 29.760, -95.363, ["oil-imports", "oil-exports", "shipping", "energy", "commodities"], ["earth.digitraffic-ais-vessels", "earth.hellenic-shipping-news", "earth.keylevels-wti-crude"], "thousand barrels per day", "trade-flow", 35),
    eia_wpsr_source("earth.eia-weekly-crude-import-origins", "EIA Weekly Crude Import Origins", 8, "Weekly EIA crude-oil imports by country of origin with current/prior/year-ago flow comparisons for supply-chain and geopolitical correlation.", "Houston energy trading hub", 29.760, -95.363, ["crude-imports", "oil", "geopolitics", "shipping", "energy"], ["earth.eia-weekly-petroleum-trade", "earth.gdelt-global-news-events", "earth.keylevels-wti-crude"], "thousand barrels per day", "import-flow", 25),
]
for source in EIA_WPSR_SOURCES:
    if source["id"] == "earth.eia-weekly-petroleum-balance":
        source["x-wwv-source"]["flowUnit"] = "thousand barrels per day"
        source["x-wwv-source"]["flowValueKind"] = "supply-demand-flow"

NEWS_AND_TRADING_SOURCES.extend(EIA_WPSR_SOURCES)
NEWS_AND_TRADING_SOURCES.append(eia_natgas_storage_source())
NEWS_AND_TRADING_SOURCES.append(cboe_daily_options_statistics_source())
NEWS_AND_TRADING_SOURCES.append(finra_short_volume_source())
NEWS_AND_TRADING_SOURCES.append(caiso_power_price_source())
NEWS_AND_TRADING_SOURCES.append(caiso_net_demand_source())
NEWS_AND_TRADING_SOURCES.append(caiso_fuel_mix_source())
NEWS_AND_TRADING_SOURCES.append(caiso_ra_capacity_source())
NEWS_AND_TRADING_SOURCES.append(nyiso_power_price_source())
NEWS_AND_TRADING_SOURCES.append(nyiso_fuel_mix_source())
NEWS_AND_TRADING_SOURCES.append(nyiso_load_forecast_source())
NEWS_AND_TRADING_SOURCES.append(elexon_power_price_source())
NEWS_AND_TRADING_SOURCES.append(elexon_system_prices_source())
NEWS_AND_TRADING_SOURCES.append(elexon_generation_mix_source())
NEWS_AND_TRADING_SOURCES.append(ieso_power_price_source())
NEWS_AND_TRADING_SOURCES.append(ieso_fuel_mix_source())
NEWS_AND_TRADING_SOURCES.append(ieso_intertie_flows_source())
NEWS_AND_TRADING_SOURCES.append(ieso_rt_intertie_lmp_source())
NEWS_AND_TRADING_SOURCES.append(ieso_variable_generation_forecast_source())
NEWS_AND_TRADING_SOURCES.append(ieso_adequacy_source())
NEWS_AND_TRADING_SOURCES.append(ieso_dayahead_zonal_price_source())
NEWS_AND_TRADING_SOURCES.append(ieso_dayahead_intertie_lmp_source())
NEWS_AND_TRADING_SOURCES.append(ieso_rt_intertie_or_lmp_source())
NEWS_AND_TRADING_SOURCES.append(aemo_tradingis_source())
NEWS_AND_TRADING_SOURCES.append(aemo_dispatchis_source())
NEWS_AND_TRADING_SOURCES.append(aemo_predispatch_source())
NEWS_AND_TRADING_SOURCES.append(ercot_power_price_source())
NEWS_AND_TRADING_SOURCES.append(ercot_fuel_mix_source())
NEWS_AND_TRADING_SOURCES.append(ercot_supply_demand_source())
NEWS_AND_TRADING_SOURCES.append(ercot_system_demand_source())
NEWS_AND_TRADING_SOURCES.append(ercot_ancillary_services_source())
NEWS_AND_TRADING_SOURCES.append(ercot_dc_tie_flows_source())
NEWS_AND_TRADING_SOURCES.append(miso_power_price_source())
NEWS_AND_TRADING_SOURCES.append(miso_generation_mix_source())
NEWS_AND_TRADING_SOURCES.append(spp_power_price_source())
NEWS_AND_TRADING_SOURCES.append(miso_ancillary_price_source())
NEWS_AND_TRADING_SOURCES.append(miso_renewable_generation_source())
NEWS_AND_TRADING_SOURCES.append(miso_realtime_load_source())
NEWS_AND_TRADING_SOURCES.append(miso_binding_constraints_source())
NEWS_AND_TRADING_SOURCES.append(miso_reserve_margin_source())
NEWS_AND_TRADING_SOURCES.append(miso_generation_outages_source())
NEWS_AND_TRADING_SOURCES.append(miso_scheduled_interchange_source())
NEWS_AND_TRADING_SOURCES.append(miso_regional_transfer_source())
NEWS_AND_TRADING_SOURCES.append(miso_area_control_error_source())
NEWS_AND_TRADING_SOURCES.append(isone_fiveminute_lmp_source())
NEWS_AND_TRADING_SOURCES.append(isone_single_source_contingency_source())
NEWS_AND_TRADING_SOURCES.append(isone_transfer_capability_source())
NEWS_AND_TRADING_SOURCES.append(isone_fiveminute_system_load_source())
NEWS_AND_TRADING_SOURCES.append(isone_zonal_load_source())
NEWS_AND_TRADING_SOURCES.append(isone_dayahead_demand_source())
NEWS_AND_TRADING_SOURCES.append(isone_dayahead_lmp_source())
NEWS_AND_TRADING_SOURCES.append(isone_dispatch_fuel_mix_source())
NEWS_AND_TRADING_SOURCES.append(isone_reliability_load_forecast_source())
NEWS_AND_TRADING_SOURCES.append(isone_hourly_system_demand_source())
NEWS_AND_TRADING_SOURCES.append(isone_dart_lmp_source())
NEWS_AND_TRADING_SOURCES.append(isone_transmission_outage_source("short-term", "ISO-NE Short-Term Transmission Outages", "short-term"))
NEWS_AND_TRADING_SOURCES.append(isone_transmission_outage_source("long-term", "ISO-NE Long-Term Transmission Outages", "long-term"))




NEWS_AND_TRADING_SOURCES.extend(GLOBAL_MARKET_NEWS_SOURCES)

NEWS_AND_TRADING_SOURCES.extend(OFFICIAL_AND_DIRECT_NEWS_SOURCES)
NEWS_AND_TRADING_SOURCES.append(treasury_yield_source())
NEWS_AND_TRADING_SOURCES.append(contextualize(
    manifest(
        "earth.treasury-tga-liquidity", "US Treasury TGA Liquidity",
        "Official Daily Treasury Statement operating cash balance: TGA opening/closing balance, deposits, withdrawals, daily/monthly liquidity injections or drains, key levels, MSA, and money-market correlations.",
        "economic", "https://api.fiscaldata.treasury.gov/services/api/fiscal_service/v1/accounting/dts/operating_cash_balance?sort=-record_date&page%5Bsize%5D=40", "treasury-tga-liquidity", 21600000, "#eab308", 1,
        headers={"user-agent": "WorldWideView-Rust/0.1", "accept": "application/json"},
        homepage="https://fiscaldata.treasury.gov/datasets/daily-treasury-statement/operating-cash-balance",
        license_name="US Treasury FiscalData public data",
    ),
    "US Treasury Washington DC", 38.895, -77.036, "treasury-liquidity", "rates",
    ["Treasury", "TGA", "liquidity", "money-markets", "rates", "central-banks"],
    ["earth.nyfed-reference-rates", "earth.nyfed-reverse-repo-operations", "earth.nyfed-soma-holdings", "earth.treasury-yield-curve", "earth.treasury-bill-auctions"],
))
NEWS_AND_TRADING_SOURCES.append(contextualize(
    manifest(
        "earth.sec-fails-to-deliver", "SEC Market Fails-To-Deliver",
        "Official SEC NSCC fails-to-deliver settlement balances: aggregate market settlement stress, top failed securities, dollar exposure, concentration, daily balance momentum, key levels, MSA, and short-selling correlations.",
        "market", "https://www.sec.gov/data-research/sec-markets-data/fails-deliver-data", "sec-ftd", 21600000, "#ef4444", 31,
        headers={"user-agent": "WorldWideView-Rust/0.1 research@worldwideview.invalid", "accept": "text/html,application/zip,text/plain"},
        homepage="https://www.sec.gov/data-research/sec-markets-data/fails-deliver-data",
        license_name="SEC public data",
    ),
    "US Securities and Exchange Commission Washington DC", 38.8977, -77.0365, "settlement-risk", "equities",
    ["SEC", "fails-to-deliver", "settlement-risk", "short-selling", "borrow-scarcity", "market-microstructure"],
    ["earth.finra-daily-short-volume", "earth.sec-edgar-latest-filings", "earth.cboe-daily-options-market-statistics"],
))
NEWS_AND_TRADING_SOURCES.append(nyfed_source(
    "earth.nyfed-reference-rates", "NY Fed Reference Rates",
    "Official New York Fed latest SOFR, EFFR, OBFR, TGCR, BGCR, and SOFR averages/index values with percentile dispersion, volume, SOFR-EFFR funding stress, key levels, MSA, and money-market correlations.",
    "https://markets.newyorkfed.org/api/rates/all/latest.json", "nyfed-reference-rates", 6, 21600000,
    ["rates", "liquidity", "money-markets", "SOFR", "EFFR", "central-banks"],
    ["earth.treasury-yield-curve", "earth.treasury-note-auctions", "earth.fred-sofr", "earth.google-news-central-banks-rates"],
))
NEWS_AND_TRADING_SOURCES.append(nyfed_source(
    "earth.nyfed-reverse-repo-operations", "NY Fed Reverse Repo Liquidity",
    "Official New York Fed reverse-repo operation results with accepted/submitted amounts, allocation ratio, counterparties, award rate, recent liquidity drainage/absorption, key levels, MSA, and money-market correlations.",
    "https://markets.newyorkfed.org/api/rp/reverserepo/all/results/last/5.json", "nyfed-reverse-repo", 1, 3600000,
    ["rates", "liquidity", "reverse-repo", "money-markets", "central-banks"],
    ["earth.nyfed-reference-rates", "earth.treasury-bill-auctions", "earth.fred-sofr", "earth.google-news-central-banks-rates"], "#22d3ee",
))
NEWS_AND_TRADING_SOURCES.append(nyfed_source(
    "earth.nyfed-soma-holdings", "NY Fed SOMA Holdings",
    "Official Federal Reserve SOMA balance-sheet holdings with total size, weekly/four-week runoff or expansion, bills, notes/bonds, TIPS, MBS, agencies, key levels, MSA, and liquidity correlations.",
    "https://markets.newyorkfed.org/api/soma/summary.json", "nyfed-soma-holdings", 1, 21600000,
    ["rates", "liquidity", "SOMA", "balance-sheet", "quantitative-tightening", "central-banks"],
    ["earth.nyfed-reference-rates", "earth.nyfed-reverse-repo-operations", "earth.treasury-yield-curve", "earth.fred-sofr"], "#818cf8",
))




SEC_COMPANY_FILINGS_SPECS = [
    ("earth.sec-aapl-filings", "SEC Apple Corporate Filings", 320193, "AAPL", "Apple Inc.", "Apple headquarters Cupertino", 37.334, -122.009, "technology-equity", ["AAPL", "technology", "earnings", "SEC"], ["earth.options-apple", "earth.keylevels-apple"]),
    ("earth.sec-msft-filings", "SEC Microsoft Corporate Filings", 789019, "MSFT", "Microsoft Corp.", "Microsoft headquarters Redmond", 47.642, -122.131, "technology-equity", ["MSFT", "technology", "cloud", "SEC"], ["earth.options-microsoft", "earth.keylevels-microsoft"]),
    ("earth.sec-nvda-filings", "SEC Nvidia Corporate Filings", 1045810, "NVDA", "NVIDIA Corp.", "Nvidia headquarters Santa Clara", 37.370, -121.963, "semiconductor-equity", ["NVDA", "semiconductors", "AI", "SEC"], ["earth.options-nvidia", "earth.keylevels-nvidia"]),
    ("earth.sec-amzn-filings", "SEC Amazon Corporate Filings", 1018724, "AMZN", "Amazon.com Inc.", "Amazon headquarters Seattle", 47.622, -122.336, "technology-equity", ["AMZN", "e-commerce", "cloud", "SEC"], ["earth.options-amazon", "earth.keylevels-amazon"]),
    ("earth.sec-meta-filings", "SEC Meta Corporate Filings", 1326801, "META", "Meta Platforms Inc.", "Meta headquarters Menlo Park", 37.484, -122.148, "technology-equity", ["META", "technology", "advertising", "SEC"], ["earth.options-meta", "earth.keylevels-meta"]),
    ("earth.sec-googl-filings", "SEC Alphabet Corporate Filings", 1652044, "GOOGL", "Alphabet Inc.", "Alphabet headquarters Mountain View", 37.422, -122.084, "technology-equity", ["GOOGL", "technology", "advertising", "SEC"], ["earth.options-alphabet", "earth.keylevels-alphabet"]),
    ("earth.sec-jpm-filings", "SEC JPMorgan Corporate Filings", 19617, "JPM", "JPMorgan Chase & Co.", "JPMorgan headquarters New York", 40.755, -73.975, "financial-equity", ["JPM", "banks", "credit", "SEC"], ["earth.options-jpmorgan", "earth.keylevels-jpmorgan"]),
    ("earth.sec-cvx-filings", "SEC Chevron Corporate Filings", 93410, "CVX", "Chevron Corp.", "Chevron headquarters Houston", 29.760, -95.363, "energy-equity", ["CVX", "oil", "energy", "SEC"], ["earth.cftc-wti-crude-positioning", "earth.keylevels-wti-crude"]),
    ("earth.sec-tsla-filings", "SEC Tesla Corporate Filings", 1318605, "TSLA", "Tesla Inc.", "Tesla headquarters Austin", 30.267, -97.743, "consumer-equity", ["TSLA", "electric-vehicles", "energy", "SEC"], ["earth.options-tesla", "earth.keylevels-tesla"]),
    ("earth.sec-avgo-filings", "SEC Broadcom Corporate Filings", 1730168, "AVGO", "Broadcom Inc.", "Broadcom headquarters Palo Alto", 37.441, -122.143, "semiconductor-equity", ["AVGO", "semiconductors", "AI", "SEC"], ["earth.options-semiconductor-smh"]),
    ("earth.sec-lly-filings", "SEC Eli Lilly Corporate Filings", 59478, "LLY", "Eli Lilly & Co.", "Eli Lilly headquarters Indianapolis", 39.768, -86.158, "healthcare-equity", ["LLY", "healthcare", "pharma", "SEC"], ["earth.options-healthcare-xlv"]),
    ("earth.sec-amd-filings", "SEC AMD Corporate Filings", 2488, "AMD", "Advanced Micro Devices Inc.", "AMD headquarters Santa Clara", 37.389, -121.963, "semiconductor-equity", ["AMD", "semiconductors", "AI", "SEC"], ["earth.options-amd", "earth.keylevels-amd"]),
    ("earth.sec-nflx-filings", "SEC Netflix Corporate Filings", 1065280, "NFLX", "Netflix Inc.", "Netflix headquarters Los Gatos", 37.235, -121.962, "technology-equity", ["NFLX", "streaming", "media", "SEC"], ["earth.keylevels-nasdaq"]),
    ("earth.sec-cost-filings", "SEC Costco Corporate Filings", 909832, "COST", "Costco Wholesale Corp.", "Costco headquarters Issaquah", 47.530, -122.032, "consumer-equity", ["COST", "retail", "consumer", "SEC"], ["earth.options-staples-xlp"]),
    ("earth.sec-wmt-filings", "SEC Walmart Corporate Filings", 104169, "WMT", "Walmart Inc.", "Walmart headquarters Bentonville", 36.372, -94.208, "consumer-equity", ["WMT", "retail", "consumer", "SEC"], ["earth.options-staples-xlp"]),
    ("earth.sec-bac-filings", "SEC Bank of America Corporate Filings", 70858, "BAC", "Bank of America Corp.", "Bank of America headquarters Charlotte", 35.227, -80.843, "financial-equity", ["BAC", "banks", "credit", "SEC"], ["earth.options-financial-xlf"]),
    ("earth.sec-v-filings", "SEC Visa Corporate Filings", 1403161, "V", "Visa Inc.", "Visa headquarters San Francisco", 37.774, -122.419, "financial-equity", ["V", "payments", "consumer-credit", "SEC"], ["earth.options-financial-xlf"]),
    ("earth.sec-ma-filings", "SEC Mastercard Corporate Filings", 1141391, "MA", "Mastercard Inc.", "Mastercard headquarters Purchase", 41.044, -73.714, "financial-equity", ["MA", "payments", "consumer-credit", "SEC"], ["earth.options-financial-xlf"]),
    ("earth.sec-unh-filings", "SEC UnitedHealth Corporate Filings", 731766, "UNH", "UnitedHealth Group Inc.", "UnitedHealth headquarters Minnetonka", 44.921, -93.467, "healthcare-equity", ["UNH", "healthcare", "insurance", "SEC"], ["earth.options-healthcare-xlv"]),
    ("earth.sec-hd-filings", "SEC Home Depot Corporate Filings", 354950, "HD", "Home Depot Inc.", "Home Depot headquarters Atlanta", 33.749, -84.388, "consumer-equity", ["HD", "retail", "housing", "SEC"], ["earth.options-sp500-spy"]),
    ("earth.sec-pg-filings", "SEC Procter Gamble Corporate Filings", 80424, "PG", "Procter & Gamble Co.", "Procter and Gamble headquarters Cincinnati", 39.103, -84.512, "consumer-equity", ["PG", "consumer-staples", "SEC"], ["earth.options-staples-xlp"]),
    ("earth.sec-ko-filings", "SEC Coca Cola Corporate Filings", 21344, "KO", "Coca-Cola Co.", "Coca-Cola headquarters Atlanta", 33.749, -84.388, "consumer-equity", ["KO", "consumer-staples", "beverages", "SEC"], ["earth.options-staples-xlp"]),
    ("earth.sec-pfe-filings", "SEC Pfizer Corporate Filings", 78003, "PFE", "Pfizer Inc.", "Pfizer headquarters New York", 40.754, -73.989, "healthcare-equity", ["PFE", "healthcare", "pharma", "SEC"], ["earth.options-healthcare-xlv"]),
    ("earth.sec-csco-filings", "SEC Cisco Corporate Filings", 858877, "CSCO", "Cisco Systems Inc.", "Cisco headquarters San Jose", 37.338, -121.890, "technology-equity", ["CSCO", "technology", "networking", "SEC"], ["earth.options-technology-xlk"]),
    ("earth.sec-orcl-filings", "SEC Oracle Corporate Filings", 1341439, "ORCL", "Oracle Corp.", "Oracle headquarters Austin", 30.267, -97.743, "technology-equity", ["ORCL", "technology", "cloud", "SEC"], ["earth.options-technology-xlk"]),
    ("earth.sec-mstr-filings", "SEC Strategy Corporate Filings", 1050446, "MSTR", "Strategy Inc.", "Strategy headquarters Tysons", 38.918, -77.231, "crypto-linked-equity", ["MSTR", "Bitcoin", "crypto", "SEC"], ["earth.options-microstrategy", "earth.keylevels-bitcoin"]),
    ("earth.sec-pltr-filings", "SEC Palantir Corporate Filings", 1321655, "PLTR", "Palantir Technologies Inc.", "Palantir headquarters Denver", 39.739, -104.990, "technology-equity", ["PLTR", "AI", "defense", "SEC"], ["earth.keylevels-nasdaq"]),
    ("earth.sec-coin-filings", "SEC Coinbase Corporate Filings", 1679788, "COIN", "Coinbase Global Inc.", "Coinbase headquarters New York", 40.706, -74.011, "crypto-linked-equity", ["COIN", "crypto", "exchanges", "SEC"], ["earth.coinbase-bitcoin-orderbook", "earth.keylevels-bitcoin"]),
    ("earth.sec-fcx-filings", "SEC Freeport McMoRan Corporate Filings", 831259, "FCX", "Freeport-McMoRan Inc.", "Freeport headquarters Phoenix", 33.448, -112.074, "metals-mining-equity", ["FCX", "copper", "mining", "SEC"], ["earth.cftc-copper-positioning", "earth.keylevels-copper"]),
    ("earth.sec-nue-filings", "SEC Nucor Corporate Filings", 73309, "NUE", "Nucor Corp.", "Nucor headquarters Charlotte", 35.227, -80.843, "metals-mining-equity", ["NUE", "steel", "metals", "SEC"], ["earth.cftc-copper-positioning", "earth.google-news-metals-mining"]),
    ("earth.sec-xom-filings", "SEC ExxonMobil Corporate Filings", 2115436, "XOM", "ExxonMobil Holdings Corp.", "ExxonMobil headquarters Houston", 29.760, -95.363, "energy-equity", ["XOM", "oil", "energy", "SEC"], ["earth.options-exxon", "earth.keylevels-exxon"]),
    ("earth.sec-mu-filings", "SEC Micron Corporate Filings", 723125, "MU", "Micron Technology Inc.", "Micron headquarters Boise", 43.615, -116.202, "semiconductor-equity", ["MU", "memory", "semiconductors", "SEC"], ["earth.options-semiconductor-smh", "earth.google-news-semiconductor-technology"]),
    ("earth.sec-intc-filings", "SEC Intel Corporate Filings", 50863, "INTC", "Intel Corp.", "Intel headquarters Santa Clara", 37.387, -121.963, "semiconductor-equity", ["INTC", "semiconductors", "AI", "SEC"], ["earth.options-semiconductor-smh", "earth.google-news-semiconductor-technology"]),
    ("earth.sec-qcom-filings", "SEC Qualcomm Corporate Filings", 804328, "QCOM", "Qualcomm Inc.", "Qualcomm headquarters San Diego", 32.715, -117.161, "semiconductor-equity", ["QCOM", "semiconductors", "wireless", "SEC"], ["earth.options-semiconductor-smh", "earth.google-news-semiconductor-technology"]),
    ("earth.sec-txn-filings", "SEC Texas Instruments Corporate Filings", 97476, "TXN", "Texas Instruments Inc.", "Texas Instruments headquarters Dallas", 32.776, -96.797, "semiconductor-equity", ["TXN", "semiconductors", "industrial", "SEC"], ["earth.options-semiconductor-smh", "earth.google-news-semiconductor-technology"]),
    ("earth.sec-amat-filings", "SEC Applied Materials Corporate Filings", 6951, "AMAT", "Applied Materials Inc.", "Applied Materials headquarters Santa Clara", 37.389, -121.963, "semiconductor-equity", ["AMAT", "semiconductor-equipment", "AI", "SEC"], ["earth.options-semiconductor-smh", "earth.google-news-semiconductor-technology"]),
    ("earth.sec-uber-filings", "SEC Uber Corporate Filings", 1543151, "UBER", "Uber Technologies Inc.", "Uber headquarters San Francisco", 37.774, -122.419, "mobility-equity", ["UBER", "mobility", "delivery", "fuel-costs", "SEC"], ["earth.freightwaves-logistics-news", "earth.keylevels-wti-crude"]),
    ("earth.sec-abnb-filings", "SEC Airbnb Corporate Filings", 1559720, "ABNB", "Airbnb Inc.", "Airbnb headquarters San Francisco", 37.774, -122.419, "consumer-equity", ["ABNB", "travel", "consumer", "SEC"], ["earth.options-sp500-spy"]),
    ("earth.sec-crwd-filings", "SEC CrowdStrike Corporate Filings", 1535527, "CRWD", "CrowdStrike Holdings Inc.", "CrowdStrike headquarters Austin", 30.267, -97.743, "cybersecurity-equity", ["CRWD", "cybersecurity", "technology", "SEC"], ["earth.google-news-cyber-infrastructure", "earth.options-technology-xlk"]),
    ("earth.sec-snow-filings", "SEC Snowflake Corporate Filings", 1640147, "SNOW", "Snowflake Inc.", "Snowflake headquarters Bozeman", 45.679, -111.037, "technology-equity", ["SNOW", "cloud", "data", "SEC"], ["earth.options-technology-xlk"]),
    ("earth.sec-ddog-filings", "SEC Datadog Corporate Filings", 1561550, "DDOG", "Datadog Inc.", "Datadog headquarters New York", 40.706, -74.011, "technology-equity", ["DDOG", "cloud", "observability", "SEC"], ["earth.options-technology-xlk"]),
    ("earth.sec-net-filings", "SEC Cloudflare Corporate Filings", 1477333, "NET", "Cloudflare Inc.", "Cloudflare headquarters San Francisco", 37.774, -122.419, "cybersecurity-equity", ["NET", "cybersecurity", "internet-infrastructure", "SEC"], ["earth.google-news-cyber-infrastructure", "earth.options-technology-xlk"]),
    ("earth.sec-panw-filings", "SEC Palo Alto Networks Corporate Filings", 1327567, "PANW", "Palo Alto Networks Inc.", "Palo Alto Networks headquarters Santa Clara", 37.389, -121.963, "cybersecurity-equity", ["PANW", "cybersecurity", "technology", "SEC"], ["earth.google-news-cyber-infrastructure", "earth.options-technology-xlk"]),
    ("earth.sec-sofi-filings", "SEC SoFi Corporate Filings", 1818874, "SOFI", "SoFi Technologies Inc.", "SoFi headquarters San Francisco", 37.774, -122.419, "financial-equity", ["SOFI", "fintech", "consumer-credit", "SEC"], ["earth.options-financial-xlf", "earth.fred-bamlh0a0hym2"]),
    ("earth.sec-hood-filings", "SEC Robinhood Corporate Filings", 1783879, "HOOD", "Robinhood Markets Inc.", "Robinhood headquarters Menlo Park", 37.453, -122.181, "financial-equity", ["HOOD", "brokerage", "retail-trading", "crypto", "SEC"], ["earth.options-coinbase", "earth.keylevels-bitcoin"]),
    ("earth.sec-rivn-filings", "SEC Rivian Corporate Filings", 1874178, "RIVN", "Rivian Automotive Inc.", "Rivian headquarters Irvine", 33.684, -117.826, "consumer-equity", ["RIVN", "electric-vehicles", "consumer", "SEC"], ["earth.options-tesla", "earth.google-news-energy-commodities"]),
    ("earth.sec-f-filings", "SEC Ford Corporate Filings", 37996, "F", "Ford Motor Co.", "Ford headquarters Dearborn", 42.322, -83.176, "consumer-equity", ["Ford", "autos", "consumer", "SEC"], ["earth.options-sp500-spy", "earth.google-news-world-markets"]),
    ("earth.sec-gm-filings", "SEC General Motors Corporate Filings", 1467858, "GM", "General Motors Co.", "General Motors headquarters Detroit", 42.331, -83.045, "consumer-equity", ["GM", "autos", "consumer", "SEC"], ["earth.options-sp500-spy", "earth.google-news-world-markets"]),
    ("earth.sec-slb-filings", "SEC SLB Corporate Filings", 87347, "SLB", "SLB Ltd.", "SLB headquarters Houston", 29.760, -95.363, "energy-equity", ["SLB", "oil-services", "energy", "SEC"], ["earth.options-oil-services-oih", "earth.keylevels-wti-crude"]),
    ("earth.sec-cop-filings", "SEC ConocoPhillips Corporate Filings", 1163165, "COP", "ConocoPhillips", "ConocoPhillips headquarters Houston", 29.760, -95.363, "energy-equity", ["COP", "oil", "natural-gas", "SEC"], ["earth.options-oil-exploration-xop", "earth.keylevels-wti-crude"]),
    ("earth.sec-oxy-filings", "SEC Occidental Corporate Filings", 797468, "OXY", "Occidental Petroleum Corp.", "Occidental headquarters Houston", 29.760, -95.363, "energy-equity", ["OXY", "oil", "energy", "SEC"], ["earth.options-oil-exploration-xop", "earth.keylevels-wti-crude"]),
    ("earth.sec-cat-filings", "SEC Caterpillar Corporate Filings", 18230, "CAT", "Caterpillar Inc.", "Caterpillar headquarters Irving", 32.814, -96.949, "industrial-equity", ["CAT", "industrials", "infrastructure", "commodities", "SEC"], ["earth.google-news-world-markets", "earth.google-news-metals-mining"]),
    ("earth.sec-de-filings", "SEC Deere Corporate Filings", 315189, "DE", "Deere & Co.", "Deere headquarters Moline", 41.506, -90.515, "industrial-equity", ["DE", "agriculture", "machinery", "SEC"], ["earth.cftc-corn-positioning", "earth.cftc-soybeans-positioning"]),
    ("earth.sec-ba-filings", "SEC Boeing Corporate Filings", 12927, "BA", "Boeing Co.", "Boeing headquarters Arlington", 38.881, -77.104, "industrial-equity", ["BA", "aerospace", "aviation", "defense", "SEC"], ["earth.google-news-aviation-transport", "earth.adsb-military-aircraft"]),
    ("earth.sec-ge-filings", "SEC GE Aerospace Corporate Filings", 40545, "GE", "GE Aerospace", "GE Aerospace headquarters Cincinnati", 39.103, -84.512, "industrial-equity", ["GE", "aerospace", "industrials", "SEC"], ["earth.google-news-aviation-transport", "earth.options-sp500-spy"]),
    ("earth.sec-lmt-filings", "SEC Lockheed Martin Corporate Filings", 936468, "LMT", "Lockheed Martin Corp.", "Lockheed Martin headquarters Bethesda", 38.984, -77.094, "defense-equity", ["LMT", "defense", "aerospace", "geopolitics", "SEC"], ["earth.gdelt-global-news-events", "earth.adsb-military-aircraft"]),
    ("earth.sec-rtx-filings", "SEC RTX Corporate Filings", 101829, "RTX", "RTX Corp.", "RTX headquarters Arlington", 38.881, -77.104, "defense-equity", ["RTX", "defense", "aerospace", "geopolitics", "SEC"], ["earth.gdelt-global-news-events", "earth.adsb-military-aircraft"]),
    ("earth.sec-ups-filings", "SEC UPS Corporate Filings", 1090727, "UPS", "United Parcel Service Inc.", "UPS headquarters Atlanta", 33.749, -84.388, "logistics-equity", ["UPS", "logistics", "freight", "e-commerce", "SEC"], ["earth.freightwaves-logistics-news", "earth.adsb-louisville-cargo-traffic"]),
    ("earth.sec-fdx-filings", "SEC FedEx Corporate Filings", 1048911, "FDX", "FedEx Corp.", "FedEx headquarters Memphis", 35.149, -90.049, "logistics-equity", ["FDX", "logistics", "freight", "aviation", "SEC"], ["earth.freightwaves-logistics-news", "earth.adsb-memphis-cargo-traffic"]),
    ("earth.sec-abbvie-filings", "SEC AbbVie Inc. Corporate Filings", 1551152, "ABBV", "AbbVie Inc.", "North Chicago pharmaceutical center", 42.325, -87.841, "healthcare-equity", ['ABBV','healthcare','pharmaceuticals','SEC'], ["earth.options-abbvie", "earth.keylevels-abbvie"]),
    ("earth.sec-merck-filings", "SEC Merck & Co., Inc. Corporate Filings", 310158, "MRK", "Merck & Co., Inc.", "Rahway pharmaceutical center", 40.608, -74.277, "healthcare-equity", ['MRK','healthcare','pharmaceuticals','SEC'], ["earth.options-merck", "earth.keylevels-merck"]),
    ("earth.sec-adobe-filings", "SEC Adobe Inc. Corporate Filings", 796343, "ADBE", "Adobe Inc.", "San Jose technology center", 37.338, -121.895, "technology-equity", ['ADBE','software','AI','SEC'], ["earth.options-adobe", "earth.keylevels-adobe"]),
    ("earth.sec-salesforce-filings", "SEC Salesforce, Inc. Corporate Filings", 1108524, "CRM", "Salesforce, Inc.", "San Francisco technology center", 37.774, -122.419, "technology-equity", ['CRM','software','cloud','SEC'], ["earth.options-salesforce", "earth.keylevels-salesforce"]),
    ("earth.sec-mcdonalds-filings", "SEC McDonalds Corp. Corporate Filings", 63908, "MCD", "McDonalds Corp.", "Chicago restaurant center", 41.878, -87.632, "consumer-equity", ['MCD','restaurants','consumer','SEC'], ["earth.options-mcdonalds", "earth.keylevels-mcdonalds"]),
    ("earth.sec-wells-fargo-filings", "SEC Wells Fargo & Company Corporate Filings", 72971, "WFC", "Wells Fargo & Company", "San Francisco banking center", 37.774, -122.419, "financial-equity", ['WFC','banks','credit','SEC'], ["earth.options-wells-fargo", "earth.keylevels-wells-fargo"]),
    ("earth.sec-thermo-fisher-filings", "SEC Thermo Fisher Scientific Inc. Corporate Filings", 97745, "TMO", "Thermo Fisher Scientific Inc.", "Waltham life-sciences center", 42.376, -71.248, "healthcare-equity", ['TMO','life-sciences','healthcare','SEC'], ["earth.options-thermo-fisher", "earth.keylevels-thermo-fisher"]),
    ("earth.sec-accenture-filings", "SEC Accenture plc Corporate Filings", 1467373, "ACN", "Accenture plc", "Dublin professional-services center", 53.349, -6.260, "technology-equity", ['ACN','consulting','enterprise-services','SEC'], ["earth.options-accenture", "earth.keylevels-accenture"]),
    ("earth.sec-danaher-filings", "SEC Danaher Corp. Corporate Filings", 313616, "DHR", "Danaher Corp.", "Washington life-sciences center", 38.907, -77.036, "healthcare-equity", ['DHR','life-sciences','healthcare','SEC'], ["earth.options-danaher", "earth.keylevels-danaher"]),
    ("earth.sec-linde-filings", "SEC Linde plc Corporate Filings", 1707925, "LIN", "Linde plc", "Guildford industrial-gases center", 51.236, -0.570, "industrial-equity", ['LIN','industrial-gases','materials','SEC'], ["earth.options-linde", "earth.keylevels-linde"]),
    ("earth.sec-nextera-filings", "SEC NextEra Energy Inc. Corporate Filings", 753308, "NEE", "NextEra Energy Inc.", "Juno Beach utility center", 26.889, -80.057, "utility-equity", ['NEE','utilities','renewable-energy','SEC'], ["earth.options-nextera", "earth.keylevels-nextera"]),
    ("earth.sec-philip-morris-filings", "SEC Philip Morris International Inc. Corporate Filings", 1413329, "PM", "Philip Morris International Inc.", "New York consumer center", 40.706, -74.011, "consumer-equity", ['PM','consumer-staples','tobacco','SEC'], ["earth.options-philip-morris", "earth.keylevels-philip-morris"]),
    ("earth.sec-honeywell-filings", "SEC Honeywell International Inc. Corporate Filings", 773840, "HON", "Honeywell International Inc.", "Charlotte industrial center", 35.227, -80.843, "industrial-equity", ['HON','industrials','automation','SEC'], ["earth.options-honeywell", "earth.keylevels-honeywell"]),
    ("earth.sec-lowes-filings", "SEC Lowes Companies Inc. Corporate Filings", 60667, "LOW", "Lowes Companies Inc.", "Mooresville retail center", 35.584, -80.810, "consumer-equity", ['LOW','retail','housing','SEC'], ["earth.options-lowes", "earth.keylevels-lowes"]),
    ("earth.sec-ibm-filings", "SEC International Business Machines Corp. Corporate Filings", 51143, "IBM", "International Business Machines Corp.", "Armonk technology center", 41.126, -73.714, "technology-equity", ['IBM','enterprise-software','AI','SEC'], ["earth.options-ibm", "earth.keylevels-ibm"]),
    ("earth.sec-amgen-filings", "SEC Amgen Inc. Corporate Filings", 318154, "AMGN", "Amgen Inc.", "Thousand Oaks biotech center", 34.170, -118.837, "healthcare-equity", ['AMGN','biotech','pharmaceuticals','SEC'], ["earth.options-amgen", "earth.keylevels-amgen"]),
    ("earth.sec-starbucks-filings", "SEC Starbucks Corp. Corporate Filings", 829224, "SBUX", "Starbucks Corp.", "Seattle restaurant center", 47.606, -122.332, "consumer-equity", ['SBUX','restaurants','consumer','SEC'], ["earth.options-starbucks", "earth.keylevels-starbucks"]),
    ("earth.sec-booking-filings", "SEC Booking Holdings Inc. Corporate Filings", 1075531, "BKNG", "Booking Holdings Inc.", "Norwalk travel center", 41.117, -73.408, "consumer-equity", ['BKNG','travel','consumer','SEC'], ["earth.options-booking", "earth.keylevels-booking"]),
    ("earth.sec-intuitive-surgical-filings", "SEC Intuitive Surgical Inc. Corporate Filings", 1035267, "ISRG", "Intuitive Surgical Inc.", "Sunnyvale medical-device center", 37.368, -122.036, "healthcare-equity", ['ISRG','medical-devices','healthcare','SEC'], ["earth.options-intuitive-surgical", "earth.keylevels-intuitive-surgical"]),
    ("earth.sec-servicenow-filings", "SEC ServiceNow, Inc. Corporate Filings", 1373715, "NOW", "ServiceNow, Inc.", "Santa Clara software center", 37.354, -121.955, "technology-equity", ['NOW','software','cloud','SEC'], ["earth.options-servicenow", "earth.keylevels-servicenow"]),
    ("earth.sec-intuit-filings", "SEC Intuit Inc. Corporate Filings", 896878, "INTU", "Intuit Inc.", "Mountain View software center", 37.422, -122.084, "technology-equity", ['INTU','software','fintech','SEC'], ["earth.options-intuit", "earth.keylevels-intuit"]),
    ("earth.sec-att-filings", "SEC AT&T Inc. Corporate Filings", 732717, "T", "AT&T Inc.", "Dallas telecom center", 32.776, -96.797, "communication-equity", ['T','telecom','communications','SEC'], ["earth.options-att", "earth.keylevels-att"]),
    ("earth.sec-verizon-filings", "SEC Verizon Communications Inc. Corporate Filings", 732712, "VZ", "Verizon Communications Inc.", "New York telecom center", 40.706, -74.011, "communication-equity", ['VZ','telecom','communications','SEC'], ["earth.options-verizon", "earth.keylevels-verizon"]),
    ("earth.sec-comcast-filings", "SEC Comcast Corp. Corporate Filings", 1166691, "CMCSA", "Comcast Corp.", "Philadelphia media center", 39.952, -75.165, "communication-equity", ['CMCSA','media','broadband','SEC'], ["earth.options-comcast", "earth.keylevels-comcast"]),
    ("earth.sec-nike-filings", "SEC Nike, Inc. Corporate Filings", 320187, "NKE", "Nike, Inc.", "Beaverton consumer center", 45.487, -122.803, "consumer-equity", ['NKE','consumer','apparel','SEC'], ["earth.options-nike", "earth.keylevels-nike"]),
    ("earth.sec-disney-filings", "SEC Walt Disney Co. Corporate Filings", 1744489, "DIS", "Walt Disney Co.", "Burbank media center", 34.180, -118.309, "communication-equity", ['DIS','media','entertainment','SEC'], ["earth.options-disney", "earth.keylevels-disney"]),
    ("earth.sec-tsmc-filings", "SEC Taiwan Semiconductor Manufacturing Co. Ltd. Corporate Filings", 1046179, "TSM", "Taiwan Semiconductor Manufacturing Co. Ltd.", "Hsinchu semiconductor center", 24.803, 120.965, "semiconductor-equity", ['TSM','semiconductors','foundry','Taiwan','SEC'], ["earth.options-tsmc", "earth.keylevels-tsmc"]),
    ("earth.sec-alibaba-filings", "SEC Alibaba Group Holding Ltd. Corporate Filings", 1577552, "BABA", "Alibaba Group Holding Ltd.", "Hangzhou ecommerce center", 30.274, 120.155, "consumer-equity", ['BABA','ecommerce','China','cloud','SEC'], ["earth.options-alibaba", "earth.keylevels-alibaba"]),
    ("earth.sec-asml-filings", "SEC ASML Holding NV Corporate Filings", 937966, "ASML", "ASML Holding NV", "Veldhoven semiconductor-equipment center", 51.415, 5.409, "semiconductor-equity", ['ASML','semiconductors','lithography','equipment','SEC'], ["earth.options-asml", "earth.keylevels-asml"]),
    ("earth.sec-novo-nordisk-filings", "SEC Novo Nordisk A/S Corporate Filings", 353278, "NVO", "Novo Nordisk A/S", "Bagsvaerd pharmaceutical center", 55.762, 12.455, "healthcare-equity", ['NVO','pharmaceuticals','GLP-1','healthcare','SEC'], ["earth.options-novo-nordisk", "earth.keylevels-novo-nordisk"]),
    ("earth.sec-toyota-filings", "SEC Toyota Motor Corp. Corporate Filings", 1094517, "TM", "Toyota Motor Corp.", "Toyota City automotive center", 35.082, 137.156, "consumer-equity", ['TM','automobiles','manufacturing','SEC'], ["earth.options-toyota", "earth.keylevels-toyota"]),
    ("earth.sec-sap-filings", "SEC SAP SE Corporate Filings", 1000184, "SAP", "SAP SE", "Walldorf software center", 49.306, 8.642, "technology-equity", ['SAP','software','enterprise-software','SEC'], ["earth.options-sap", "earth.keylevels-sap"]),
    ("earth.sec-arm-holdings-filings", "SEC Arm Holdings plc Corporate Filings", 1973239, "ARM", "Arm Holdings plc", "Cambridge semiconductor center", 52.205, 0.119, "semiconductor-equity", ['ARM','semiconductors','CPU','AI','SEC'], ["earth.options-arm-holdings", "earth.keylevels-arm-holdings"]),
    ("earth.sec-zscaler-filings", "SEC Zscaler, Inc. Corporate Filings", 1713683, "ZS", "Zscaler, Inc.", "San Jose cybersecurity center", 37.338, -121.895, "cybersecurity-equity", ['ZS','cybersecurity','cloud','SEC'], ["earth.options-zscaler", "earth.keylevels-zscaler"]),
    ("earth.sec-mongodb-filings", "SEC MongoDB, Inc. Corporate Filings", 1441816, "MDB", "MongoDB, Inc.", "New York software center", 40.706, -74.011, "technology-equity", ['MDB','software','databases','SEC'], ["earth.options-mongodb", "earth.keylevels-mongodb"]),
    ("earth.sec-shopify-filings", "SEC Shopify Inc. Corporate Filings", 1594805, "SHOP", "Shopify Inc.", "Ottawa ecommerce center", 45.421, -75.697, "technology-equity", ['SHOP','ecommerce','software','SEC'], ["earth.options-shopify", "earth.keylevels-shopify"]),
    ("earth.sec-paypal-filings", "SEC PayPal Holdings, Inc. Corporate Filings", 1633917, "PYPL", "PayPal Holdings, Inc.", "San Jose payments center", 37.338, -121.895, "financial-equity", ['PYPL','payments','fintech','SEC'], ["earth.options-paypal", "earth.keylevels-paypal"]),
    ("earth.sec-blackstone-filings", "SEC Blackstone Inc. Corporate Filings", 1393818, "BX", "Blackstone Inc.", "New York asset-management center", 40.706, -74.011, "financial-equity", ['BX','asset-management','private-equity','SEC'], ["earth.options-blackstone", "earth.keylevels-blackstone"]),
    ("earth.sec-blackrock-filings", "SEC BlackRock, Inc. Corporate Filings", 2012383, "BLK", "BlackRock, Inc.", "New York asset-management center", 40.706, -74.011, "financial-equity", ['BLK','asset-management','ETFs','SEC'], ["earth.options-blackrock", "earth.keylevels-blackrock"]),
    ("earth.sec-goldman-sachs-filings", "SEC Goldman Sachs Group Inc. Corporate Filings", 886982, "GS", "Goldman Sachs Group Inc.", "New York banking center", 40.706, -74.011, "financial-equity", ['GS','banks','capital-markets','SEC'], ["earth.options-goldman-sachs", "earth.keylevels-goldman-sachs"]),
    ("earth.sec-morgan-stanley-filings", "SEC Morgan Stanley Corporate Filings", 895421, "MS", "Morgan Stanley", "New York banking center", 40.706, -74.011, "financial-equity", ['MS','banks','capital-markets','SEC'], ["earth.options-morgan-stanley", "earth.keylevels-morgan-stanley"]),
    ("earth.sec-citigroup-filings", "SEC Citigroup Inc. Corporate Filings", 831001, "C", "Citigroup Inc.", "New York banking center", 40.706, -74.011, "financial-equity", ['C','banks','credit','SEC'], ["earth.options-citigroup", "earth.keylevels-citigroup"]),
    ("earth.sec-charles-schwab-filings", "SEC Charles Schwab Corp. Corporate Filings", 316709, "SCHW", "Charles Schwab Corp.", "Westlake brokerage center", 32.991, -97.193, "financial-equity", ['SCHW','brokerage','asset-management','SEC'], ["earth.options-charles-schwab", "earth.keylevels-charles-schwab"]),
    ("earth.sec-progressive-filings", "SEC Progressive Corp. Corporate Filings", 80661, "PGR", "Progressive Corp.", "Mayfield Village insurance center", 41.548, -81.443, "financial-equity", ['PGR','insurance','financials','SEC'], ["earth.options-progressive", "earth.keylevels-progressive"]),
    ("earth.sec-chubb-filings", "SEC Chubb Ltd. Corporate Filings", 896159, "CB", "Chubb Ltd.", "Zurich insurance center", 47.376, 8.541, "financial-equity", ['CB','insurance','financials','SEC'], ["earth.options-chubb", "earth.keylevels-chubb"]),
    ("earth.sec-travelers-filings", "SEC Travelers Companies, Inc. Corporate Filings", 86312, "TRV", "Travelers Companies, Inc.", "New York insurance center", 40.706, -74.011, "financial-equity", ['TRV','insurance','financials','SEC'], ["earth.options-travelers", "earth.keylevels-travelers"]),
    ("earth.sec-american-express-filings", "SEC American Express Co. Corporate Filings", 4962, "AXP", "American Express Co.", "New York payments center", 40.706, -74.011, "financial-equity", ['AXP','payments','consumer-credit','SEC'], ["earth.options-american-express", "earth.keylevels-american-express"]),
    ("earth.sec-sp-global-filings", "SEC S&P Global Inc. Corporate Filings", 64040, "SPGI", "S&P Global Inc.", "New York financial-data center", 40.706, -74.011, "financial-equity", ['SPGI','financial-data','credit-ratings','SEC'], ["earth.options-sp-global", "earth.keylevels-sp-global"]),
    ("earth.sec-johnson-johnson-filings", "SEC Johnson & Johnson Corporate Filings", 200406, "JNJ", "Johnson & Johnson", "New Brunswick healthcare center", 40.487, -74.444, "healthcare-equity", ['JNJ', 'healthcare', 'pharmaceuticals', 'SEC'], ["earth.options-johnson-johnson", "earth.keylevels-johnson-johnson"]),
    ("earth.sec-pepsico-filings", "SEC PepsiCo Corporate Filings", 77476, "PEP", "PepsiCo Inc.", "Purchase consumer center", 41.040, -73.715, "consumer-equity", ['PEP', 'consumer-staples', 'beverages', 'SEC'], ["earth.options-pepsico", "earth.keylevels-pepsico"]),

    ("earth.sec-mara-filings", "SEC MARA Holdings Corporate Filings", 1507605, "MARA", "MARA Holdings, Inc.", "Fort Lauderdale bitcoin-mining center", 26.122, -80.137, "crypto-equity", ["MARA", "MARA Holdings", "Bitcoin", "crypto-mining", "SEC"], ["earth.options-mara", "earth.keylevels-mara", "earth.sec-mara-fundamentals"]),
    ("earth.sec-riot-platforms-filings", "SEC Riot Platforms Corporate Filings", 1167419, "RIOT", "Riot Platforms, Inc.", "Castle Rock bitcoin-mining center", 39.372, -104.856, "crypto-equity", ["RIOT", "Riot Platforms", "Bitcoin", "crypto-mining", "SEC"], ["earth.options-riot-platforms", "earth.keylevels-riot-platforms", "earth.sec-riot-platforms-fundamentals"]),
    ("earth.sec-cleanspark-filings", "SEC CleanSpark Corporate Filings", 827876, "CLSK", "CLEANSPARK, INC.", "Henderson bitcoin-mining center", 36.04, -115.037, "crypto-equity", ["CLSK", "CleanSpark", "Bitcoin", "crypto-mining", "SEC"], ["earth.options-cleanspark", "earth.keylevels-cleanspark"]),
    ("earth.sec-hut-8-filings", "SEC Hut 8 Corporate Filings", 1964789, "HUT", "Hut 8 Corp.", "Miami bitcoin-mining center", 25.761, -80.191, "crypto-equity", ["HUT", "Hut 8", "Bitcoin", "crypto-mining", "SEC"], ["earth.options-hut-8", "earth.keylevels-hut-8", "earth.sec-hut-8-fundamentals"]),
    ("earth.sec-terawulf-filings", "SEC TeraWulf Corporate Filings", 1083301, "WULF", "TERAWULF INC.", "Easton Maryland corporate center", 38.774, -76.076, "crypto-equity", ["WULF", "TeraWulf", "Bitcoin", "crypto-mining", "SEC"], ["earth.options-terawulf", "earth.keylevels-terawulf", "earth.sec-terawulf-fundamentals"]),
    ("earth.sec-core-scientific-filings", "SEC Core Scientific Corporate Filings", 1839341, "CORZ", "Core Scientific, Inc./tx", "Austin bitcoin-mining center", 30.267, -97.743, "crypto-equity", ["CORZ", "Core Scientific", "Bitcoin", "crypto-mining", "SEC"], ["earth.options-core-scientific", "earth.keylevels-core-scientific", "earth.sec-core-scientific-fundamentals"]),
    ("earth.sec-roblox-filings", "SEC Roblox Corporate Filings", 1315098, "RBLX", "Roblox Corp", "San Mateo gaming center", 37.562, -122.325, "consumer-equity", ["RBLX", "Roblox", "gaming", "consumer", "SEC"], ["earth.options-roblox", "earth.keylevels-roblox", "earth.sec-roblox-fundamentals"]),
    ("earth.sec-draftkings-filings", "SEC DraftKings Corporate Filings", 1883685, "DKNG", "DraftKings Inc.", "Boston sports-betting center", 42.36, -71.058, "consumer-equity", ["DKNG", "DraftKings", "sports-betting", "gaming", "SEC"], ["earth.options-draftkings", "earth.keylevels-draftkings", "earth.sec-draftkings-fundamentals"]),
    ("earth.sec-gamestop-filings", "SEC GameStop Corporate Filings", 1326380, "GME", "GameStop Corp.", "Grapevine retail center", 32.934, -97.078, "consumer-equity", ["GME", "GameStop", "retail", "meme-stocks", "SEC"], ["earth.options-gamestop", "earth.keylevels-gamestop", "earth.sec-gamestop-fundamentals"]),
    ("earth.sec-amc-entertainment-filings", "SEC AMC Entertainment Corporate Filings", 1411579, "AMC", "AMC ENTERTAINMENT HOLDINGS, INC.", "Leawood cinema center", 38.922, -94.616, "consumer-equity", ["AMC", "AMC Entertainment", "entertainment", "meme-stocks", "SEC"], ["earth.options-amc-entertainment", "earth.keylevels-amc-entertainment", "earth.sec-amc-entertainment-fundamentals"]),
    ("earth.sec-carvana-filings", "SEC Carvana Corporate Filings", 1690820, "CVNA", "CARVANA CO.", "Tempe ecommerce-auto center", 33.414, -111.943, "financial-equity", ["CVNA", "Carvana", "used-cars", "consumer-credit", "SEC"], ["earth.options-carvana", "earth.keylevels-carvana", "earth.sec-carvana-fundamentals"]),
    ("earth.sec-affirm-filings", "SEC Affirm Corporate Filings", 1820953, "AFRM", "Affirm Holdings, Inc.", "San Francisco consumer-credit center", 37.774, -122.419, "financial-equity", ["AFRM", "Affirm", "fintech", "consumer-credit", "SEC"], ["earth.options-affirm", "earth.keylevels-affirm", "earth.sec-affirm-fundamentals"]),
    ("earth.sec-upstart-filings", "SEC Upstart Corporate Filings", 1647639, "UPST", "Upstart Holdings, Inc.", "San Mateo consumer-credit center", 37.562, -122.325, "financial-equity", ["UPST", "Upstart", "fintech", "consumer-credit", "SEC"], ["earth.options-upstart", "earth.keylevels-upstart", "earth.sec-upstart-fundamentals"]),
    ("earth.sec-c3ai-filings", "SEC C3.ai Corporate Filings", 1577526, "AI", "C3.ai, Inc.", "Redwood City enterprise-AI center", 37.485, -122.236, "technology-equity", ["AI", "C3.ai", "artificial-intelligence", "software", "SEC"], ["earth.options-c3ai", "earth.keylevels-c3ai", "earth.sec-c3ai-fundamentals"]),
    ("earth.sec-supermicro-filings", "SEC Super Micro Computer Corporate Filings", 1375365, "SMCI", "Super Micro Computer, Inc.", "San Jose AI-server center", 37.338, -121.895, "semiconductor-equity", ["SMCI", "Super Micro Computer", "AI-servers", "semiconductors", "SEC"], ["earth.options-supermicro", "earth.keylevels-supermicro", "earth.sec-supermicro-fundamentals"]),
    ("earth.sec-dell-filings", "SEC Dell Technologies Corporate Filings", 1571996, "DELL", "Dell Technologies Inc.", "Round Rock computing center", 30.508, -97.678, "semiconductor-equity", ["DELL", "Dell Technologies", "AI-servers", "computing", "SEC"], ["earth.options-dell", "earth.keylevels-dell", "earth.sec-dell-fundamentals"]),
    ("earth.sec-arista-networks-filings", "SEC Arista Networks Corporate Filings", 1596532, "ANET", "Arista Networks, Inc.", "Santa Clara networking center", 37.354, -121.955, "technology-equity", ["ANET", "Arista Networks", "networking", "AI-infrastructure", "SEC"], ["earth.options-arista-networks", "earth.keylevels-arista-networks", "earth.sec-arista-networks-fundamentals"]),
    ("earth.sec-marvell-filings", "SEC Marvell Technology Corporate Filings", 1835632, "MRVL", "Marvell Technology, Inc.", "Santa Clara semiconductor center", 37.354, -121.955, "semiconductor-equity", ["MRVL", "Marvell Technology", "semiconductors", "AI-infrastructure", "SEC"], ["earth.options-marvell", "earth.keylevels-marvell", "earth.sec-marvell-fundamentals"]),
    ("earth.sec-lam-research-filings", "SEC Lam Research Corporate Filings", 707549, "LRCX", "LAM RESEARCH CORP", "Fremont semiconductor-equipment center", 37.548, -121.988, "semiconductor-equity", ["LRCX", "Lam Research", "semiconductor-equipment", "AI", "SEC"], ["earth.options-lam-research", "earth.keylevels-lam-research", "earth.sec-lam-research-fundamentals"]),
    ("earth.sec-kla-filings", "SEC KLA Corp Corporate Filings", 319201, "KLAC", "KLA CORP", "Milpitas semiconductor-equipment center", 37.428, -121.907, "semiconductor-equity", ["KLAC", "KLA Corp", "semiconductor-equipment", "AI", "SEC"], ["earth.options-kla", "earth.keylevels-kla", "earth.sec-kla-fundamentals"]),
    ("earth.sec-applovin-filings", "SEC AppLovin Corporate Filings", 1751008, "APP", "AppLovin Corp", "Palo Alto advertising-technology center", 37.441, -122.143, "technology-equity", ["APP", "AppLovin", "advertising", "software", "SEC"], ["earth.options-applovin", "earth.keylevels-applovin", "earth.sec-applovin-fundamentals"]),
    ("earth.sec-take-two-filings", "SEC Take-Two Interactive Corporate Filings", 946581, "TTWO", "TAKE TWO INTERACTIVE SOFTWARE INC", "New York gaming center", 40.706, -74.011, "consumer-equity", ["TTWO", "Take-Two Interactive", "gaming", "entertainment", "SEC"], ["earth.options-take-two", "earth.keylevels-take-two", "earth.sec-take-two-fundamentals"]),
    ("earth.sec-lucid-filings", "SEC Lucid Group Corporate Filings", 1811210, "LCID", "Lucid Group, Inc.", "Newark electric-vehicle center", 37.52, -122.03, "consumer-equity", ["LCID", "Lucid Group", "electric-vehicles", "automobiles", "SEC"], ["earth.options-lucid", "earth.keylevels-lucid", "earth.sec-lucid-fundamentals"]),
    ("earth.sec-first-solar-filings", "SEC First Solar Corporate Filings", 1274494, "FSLR", "FIRST SOLAR, INC.", "Tempe solar center", 33.414, -111.943, "energy-equity", ["FSLR", "First Solar", "solar", "renewable-energy", "SEC"], ["earth.options-first-solar", "earth.keylevels-first-solar", "earth.sec-first-solar-fundamentals"]),
    ("earth.sec-enphase-filings", "SEC Enphase Energy Corporate Filings", 1463101, "ENPH", "Enphase Energy, Inc.", "Fremont solar-electronics center", 37.548, -121.988, "energy-equity", ["ENPH", "Enphase Energy", "solar", "renewable-energy", "SEC"], ["earth.options-enphase", "earth.keylevels-enphase", "earth.sec-enphase-fundamentals"]),
    ("earth.sec-oklo-filings", "SEC Oklo Corporate Filings", 1849056, "OKLO", "Oklo Inc.", "Santa Clara nuclear-energy center", 37.354, -121.955, "energy-equity", ["OKLO", "Oklo", "nuclear-energy", "power", "SEC"], ["earth.options-oklo", "earth.keylevels-oklo", "earth.sec-oklo-fundamentals"]),
    ("earth.sec-nuscale-filings", "SEC NuScale Power Corporate Filings", 1822966, "SMR", "NUSCALE POWER Corp", "Portland nuclear-energy center", 45.515, -122.678, "energy-equity", ["SMR", "NuScale Power", "nuclear-energy", "power", "SEC"], ["earth.options-nuscale", "earth.keylevels-nuscale", "earth.sec-nuscale-fundamentals"]),
    ("earth.sec-nano-nuclear-filings", "SEC Nano Nuclear Energy Corporate Filings", 1923891, "NNE", "Nano Nuclear Energy Inc.", "New York nuclear-energy center", 40.706, -74.011, "energy-equity", ["NNE", "Nano Nuclear Energy", "nuclear-energy", "power", "SEC"], ["earth.options-nano-nuclear", "earth.keylevels-nano-nuclear", "earth.sec-nano-nuclear-fundamentals"]),
    ("earth.sec-ionq-filings", "SEC IonQ Corporate Filings", 1824920, "IONQ", "IonQ, Inc.", "College Park quantum-computing center", 38.98, -76.937, "technology-equity", ["IONQ", "IonQ", "quantum-computing", "technology", "SEC"], ["earth.options-ionq", "earth.keylevels-ionq", "earth.sec-ionq-fundamentals"]),
    ("earth.sec-rigetti-filings", "SEC Rigetti Computing Corporate Filings", 1838359, "RGTI", "Rigetti Computing, Inc.", "Berkeley quantum-computing center", 37.871, -122.272, "technology-equity", ["RGTI", "Rigetti Computing", "quantum-computing", "technology", "SEC"], ["earth.options-rigetti", "earth.keylevels-rigetti", "earth.sec-rigetti-fundamentals"]),
    ("earth.sec-dwave-quantum-filings", "SEC D-Wave Quantum Corporate Filings", 1907982, "QBTS", "D-Wave Quantum Inc.", "Burnaby quantum-computing center", 49.248, -122.98, "technology-equity", ["QBTS", "D-Wave Quantum", "quantum-computing", "technology", "SEC"], ["earth.options-dwave-quantum", "earth.keylevels-dwave-quantum", "earth.sec-dwave-quantum-fundamentals"]),
    ("earth.sec-quantum-computing-inc-filings", "SEC Quantum Computing Inc Corporate Filings", 1758009, "QUBT", "Quantum Computing Inc.", "Hoboken quantum-computing center", 40.743, -74.032, "technology-equity", ["QUBT", "Quantum Computing Inc", "quantum-computing", "technology", "SEC"], ["earth.options-quantum-computing-inc", "earth.keylevels-quantum-computing-inc", "earth.sec-quantum-computing-inc-fundamentals"]),
    ("earth.sec-ast-spacemobile-filings", "SEC AST SpaceMobile Corporate Filings", 1780312, "ASTS", "AST SpaceMobile, Inc.", "Midland satellite-connectivity center", 31.997, -102.078, "space-equity", ["ASTS", "AST SpaceMobile", "satellites", "communications", "SEC"], ["earth.options-ast-spacemobile", "earth.keylevels-ast-spacemobile", "earth.sec-ast-spacemobile-fundamentals"]),
    ("earth.sec-rocket-lab-filings", "SEC Rocket Lab Corporate Filings", 1819994, "RKLB", "Rocket Lab Corp", "Long Beach space-launch center", 33.77, -118.193, "space-equity", ["RKLB", "Rocket Lab", "space", "launch-services", "SEC"], ["earth.options-rocket-lab", "earth.keylevels-rocket-lab", "earth.sec-rocket-lab-fundamentals"]),
    ("earth.sec-intuitive-machines-filings", "SEC Intuitive Machines Corporate Filings", 1844452, "LUNR", "Intuitive Machines, Inc.", "Houston lunar-exploration center", 29.76, -95.363, "space-equity", ["LUNR", "Intuitive Machines", "space", "lunar-exploration", "SEC"], ["earth.options-intuitive-machines", "earth.keylevels-intuitive-machines", "earth.sec-intuitive-machines-fundamentals"]),
    ("earth.sec-plug-power-filings", "SEC Plug Power Corporate Filings", 1093691, "PLUG", "PLUG POWER INC", "Latham hydrogen center", 42.73, -73.78, "energy-equity", ["PLUG", "Plug Power", "hydrogen", "renewable-energy", "SEC"], ["earth.options-plug-power", "earth.keylevels-plug-power", "earth.sec-plug-power-fundamentals"]),
    ("earth.sec-fuelcell-filings", "SEC FuelCell Energy Corporate Filings", 886128, "FCEL", "FUELCELL ENERGY INC", "Danbury fuel-cell center", 41.394, -73.454, "energy-equity", ["FCEL", "FuelCell Energy", "hydrogen", "renewable-energy", "SEC"], ["earth.options-fuelcell", "earth.keylevels-fuelcell", "earth.sec-fuelcell-fundamentals"]),
]
NEWS_AND_TRADING_SOURCES.extend(sec_company_filings_source(*spec) for spec in SEC_COMPANY_FILINGS_SPECS)


NEWS_AND_TRADING_SOURCES.append(contextualize(
    manifest(
        "earth.cboe-volatility-term-structure", "Cboe Volatility Term Structure",
        "Official Cboe end-of-day volatility-index intelligence across VIX, VIX9D, VIX3M, VVIX, VXN, VXD, and SKEW with term-structure state, volatility regimes, momentum, moving averages, rolling support/resistance key levels, MSA, and options-trading correlations.",
        "economic", "https://cdn.cboe.com/api/global/us_indices/daily_prices/VIX_History.csv",
        "cboe-volatility-term-structure", 21600000, "#f97316", 20,
        homepage="https://www.cboe.com/tradable_products/vix/vix_historical_data",
        license_name="Cboe public index history; index values subject to Cboe terms",
        cluster_enabled=True,
    ),
    "Cboe Chicago options market", 41.876, -87.632, "options-volatility", "equity-options",
    ["Cboe", "VIX", "VVIX", "SKEW", "volatility", "options", "term-structure"],
    ["earth.keylevels-vix", "earth.options-sp500-spy", "earth.options-nasdaq-qqq", "earth.cftc-vix-positioning"],
))

NEWS_AND_TRADING_SOURCES.append(contextualize(
    manifest(
        "earth.nasdaq-earnings-calendar-today", "Nasdaq Earnings Calendar Today",
        "Nasdaq earnings reports scheduled today with timing, consensus EPS, prior-year EPS, market capitalization, key levels, MSA, and ticker correlations.",
        "economic", "https://api.nasdaq.com/api/calendar/earnings?date={yyyy-mm-dd}",
        "nasdaq-calendar", 3600000, "#0ea5e9", 80,
        headers={"user-agent":"Mozilla/5.0","accept":"application/json, text/plain, */*","referer":"https://www.nasdaq.com/"},
        homepage="https://www.nasdaq.com/market-activity",
        license_name="Nasdaq public market-calendar API response",
    ),
    "Nasdaq New York", 40.756, -73.986, "market-calendar", "equities",
    ["Nasdaq", "earnings", "dividends", "IPO", "economic-calendar"],
    ["earth.nasdaq-current-headlines", "earth.nasdaq-trading-halts", "earth.cboe-volatility-term-structure"],
))
NEWS_AND_TRADING_SOURCES.append(contextualize(
    manifest(
        "earth.nasdaq-earnings-calendar-tomorrow", "Nasdaq Earnings Calendar Tomorrow",
        "Nasdaq earnings reports scheduled tomorrow with timing, consensus EPS, prior-year EPS, market capitalization, key levels, MSA, and ticker correlations.",
        "economic", "https://api.nasdaq.com/api/calendar/earnings?date={yyyy-mm-dd-plus1d}",
        "nasdaq-calendar", 3600000, "#0ea5e9", 80,
        headers={"user-agent":"Mozilla/5.0","accept":"application/json, text/plain, */*","referer":"https://www.nasdaq.com/"},
        homepage="https://www.nasdaq.com/market-activity",
        license_name="Nasdaq public market-calendar API response",
    ),
    "Nasdaq New York", 40.756, -73.986, "market-calendar", "equities",
    ["Nasdaq", "earnings", "dividends", "IPO", "economic-calendar"],
    ["earth.nasdaq-current-headlines", "earth.nasdaq-trading-halts", "earth.cboe-volatility-term-structure"],
))
NEWS_AND_TRADING_SOURCES.append(contextualize(
    manifest(
        "earth.nasdaq-dividend-calendar-today", "Nasdaq Dividend Calendar Today",
        "Nasdaq ex-dividend events today with dividend amounts, annualized dividends, payment/record dates, key levels, MSA, and ticker correlations.",
        "economic", "https://api.nasdaq.com/api/calendar/dividends?date={yyyy-mm-dd}",
        "nasdaq-calendar", 3600000, "#0ea5e9", 80,
        headers={"user-agent":"Mozilla/5.0","accept":"application/json, text/plain, */*","referer":"https://www.nasdaq.com/"},
        homepage="https://www.nasdaq.com/market-activity",
        license_name="Nasdaq public market-calendar API response",
    ),
    "Nasdaq New York", 40.756, -73.986, "market-calendar", "equities",
    ["Nasdaq", "earnings", "dividends", "IPO", "economic-calendar"],
    ["earth.nasdaq-current-headlines", "earth.nasdaq-trading-halts", "earth.cboe-volatility-term-structure"],
))
NEWS_AND_TRADING_SOURCES.append(contextualize(
    manifest(
        "earth.nasdaq-dividend-calendar-tomorrow", "Nasdaq Dividend Calendar Tomorrow",
        "Nasdaq ex-dividend events tomorrow with dividend amounts, annualized dividends, payment/record dates, key levels, MSA, and ticker correlations.",
        "economic", "https://api.nasdaq.com/api/calendar/dividends?date={yyyy-mm-dd-plus1d}",
        "nasdaq-calendar", 3600000, "#0ea5e9", 80,
        headers={"user-agent":"Mozilla/5.0","accept":"application/json, text/plain, */*","referer":"https://www.nasdaq.com/"},
        homepage="https://www.nasdaq.com/market-activity",
        license_name="Nasdaq public market-calendar API response",
    ),
    "Nasdaq New York", 40.756, -73.986, "market-calendar", "equities",
    ["Nasdaq", "earnings", "dividends", "IPO", "economic-calendar"],
    ["earth.nasdaq-current-headlines", "earth.nasdaq-trading-halts", "earth.cboe-volatility-term-structure"],
))
NEWS_AND_TRADING_SOURCES.append(contextualize(
    manifest(
        "earth.nasdaq-economic-events-today", "Nasdaq Economic Events Today",
        "Global macroeconomic events scheduled today with GMT timing, consensus, actual/previous values, surprise framing, MSA, and cross-asset correlations.",
        "economic", "https://api.nasdaq.com/api/calendar/economicevents?date={yyyy-mm-dd}",
        "nasdaq-calendar", 3600000, "#0ea5e9", 80,
        headers={"user-agent":"Mozilla/5.0","accept":"application/json, text/plain, */*","referer":"https://www.nasdaq.com/"},
        homepage="https://www.nasdaq.com/market-activity",
        license_name="Nasdaq public market-calendar API response",
    ),
    "Nasdaq New York", 40.756, -73.986, "market-calendar", "equities",
    ["Nasdaq", "earnings", "dividends", "IPO", "economic-calendar"],
    ["earth.nasdaq-current-headlines", "earth.nasdaq-trading-halts", "earth.cboe-volatility-term-structure"],
))
NEWS_AND_TRADING_SOURCES.append(contextualize(
    manifest(
        "earth.nasdaq-economic-events-tomorrow", "Nasdaq Economic Events Tomorrow",
        "Global macroeconomic events scheduled tomorrow with GMT timing, consensus, actual/previous values, surprise framing, MSA, and cross-asset correlations.",
        "economic", "https://api.nasdaq.com/api/calendar/economicevents?date={yyyy-mm-dd-plus1d}",
        "nasdaq-calendar", 3600000, "#0ea5e9", 80,
        headers={"user-agent":"Mozilla/5.0","accept":"application/json, text/plain, */*","referer":"https://www.nasdaq.com/"},
        homepage="https://www.nasdaq.com/market-activity",
        license_name="Nasdaq public market-calendar API response",
    ),
    "Nasdaq New York", 40.756, -73.986, "market-calendar", "equities",
    ["Nasdaq", "earnings", "dividends", "IPO", "economic-calendar"],
    ["earth.nasdaq-current-headlines", "earth.nasdaq-trading-halts", "earth.cboe-volatility-term-structure"],
))
NEWS_AND_TRADING_SOURCES.append(contextualize(
    manifest(
        "earth.nasdaq-ipo-calendar", "Nasdaq IPO Calendar",
        "Nasdaq IPO pipeline across upcoming, filed, priced, and withdrawn deals with offer sizes, proposed prices, event dates, key levels, MSA, and capital-markets correlations.",
        "economic", "https://api.nasdaq.com/api/ipo/calendar",
        "nasdaq-calendar", 3600000, "#0ea5e9", 80,
        headers={"user-agent":"Mozilla/5.0","accept":"application/json, text/plain, */*","referer":"https://www.nasdaq.com/"},
        homepage="https://www.nasdaq.com/market-activity",
        license_name="Nasdaq public market-calendar API response",
    ),
    "Nasdaq New York", 40.756, -73.986, "market-calendar", "equities",
    ["Nasdaq", "earnings", "dividends", "IPO", "economic-calendar"],
    ["earth.nasdaq-current-headlines", "earth.nasdaq-trading-halts", "earth.cboe-volatility-term-structure"],
))


def polymarket_source(id_, name, description, tag_id, anchor_label, latitude, longitude,
                      keywords, related_layers, color="#8b5cf6"):
    url = ("https://gamma-api.polymarket.com/markets?active=true&closed=false&limit=100"
           f"&tag_id={tag_id}")
    source = rss_news_source(
        id_, name, description, url, "prediction-markets", anchor_label, latitude, longitude,
        "prediction-markets", "macro-political-risk", keywords, related_layers, color=color,
    )
    source["dataSource"]["format"] = "polymarket-markets"
    source["dataSource"]["pollInterval"] = 300000
    source["rendering"]["maxEntities"] = 100
    source["x-wwv-source"]["license"] = "Polymarket Gamma public API; market content rights remain with Polymarket"
    return source

NEWS_AND_TRADING_SOURCES.append(polymarket_source(
    'earth.polymarket-gdp-recession-markets', 'Polymarket GDP & Recession Prediction Markets',
    'Live crowd probabilities, liquidity, spreads, turnover, key probability levels, and MSA for US GDP and recession prediction markets.', 370,
    'Washington economic policy center', 38.897, -77.036,
    ['recession', 'GDP', 'macro', 'prediction-markets'], ['earth.worldbank-gdp-growth', 'earth.fred-gdpc1'],
))
NEWS_AND_TRADING_SOURCES.append(polymarket_source(
    'earth.polymarket-crypto-etf-flow-markets', 'Polymarket Crypto ETF Flow Prediction Markets',
    'Live crowd probabilities and positioning for Bitcoin and Ethereum ETF flow outcome markets.', 833,
    'New York digital-asset ETF center', 40.706, -74.011,
    ['Bitcoin', 'Ethereum', 'ETF-flows', 'crypto', 'prediction-markets'], ['earth.keylevels-bitcoin-ibit', 'earth.options-bitcoin-ibit', 'earth.keylevels-ethereum-etha'],
))
NEWS_AND_TRADING_SOURCES.append(polymarket_source(
    'earth.polymarket-international-affairs', 'Polymarket International Affairs Prediction Markets',
    'Live crowd probabilities, liquidity, turnover, and MSA for geopolitical and international-affairs event risk.', 1396,
    'Washington geopolitical policy center', 38.897, -77.036,
    ['geopolitics', 'international-affairs', 'political-risk', 'prediction-markets'], ['earth.worldbank-statements', 'earth.gdelt-global-news-events'],
))
NEWS_AND_TRADING_SOURCES.append(polymarket_source(
    'earth.polymarket-recession-watch', 'Polymarket Recession Watch',
    'Live recession-timing prediction markets with probability key levels, spread/liquidity context, and macro correlations.', 101247,
    'Washington recession-risk monitoring center', 38.897, -77.036,
    ['recession', 'macro-risk', 'business-cycle', 'prediction-markets'], ['earth.worldbank-gdp-growth', 'earth.fred-unrate'],
))
NEWS_AND_TRADING_SOURCES.append(polymarket_source(
    'earth.polymarket-macro-event-risks', 'Polymarket Macro Event Risks',
    'Live macro-event prediction markets including rates, shipping chokepoints, policy shocks, and systemic risk scenarios.', 101250,
    'Washington systemic-risk monitoring center', 38.897, -77.036,
    ['macro-events', 'rates', 'systemic-risk', 'prediction-markets'], ['earth.google-news-central-banks-rates', 'earth.keylevels-treasury-tlt'],
))
NEWS_AND_TRADING_SOURCES.append(polymarket_source(
    'earth.polymarket-ai-valuation-markets', 'Polymarket AI Valuation Prediction Markets',
    'Live crowd probabilities and market positioning for OpenAI/AI-sector valuation and technology-event outcomes.', 537,
    'San Francisco AI technology center', 37.774, -122.419,
    ['OpenAI', 'AI', 'technology', 'valuation', 'prediction-markets'], ['earth.keylevels-etf-qqq', 'earth.mittechreview-ai-news'],
))

def kalshi_source(id_, name, description, series_ticker, anchor_label, latitude, longitude,
                  keywords, related_layers, color="#14b8a6", event_ticker=None):
    url = ("https://api.elections.kalshi.com/trade-api/v2/markets?status=open&limit=100"
           f"&series_ticker={series_ticker}")
    if event_ticker:
        url = ("https://api.elections.kalshi.com/trade-api/v2/markets?status=open&limit=100"
               f"&event_ticker={event_ticker}")
    source = rss_news_source(
        id_, name, description, url, "prediction-markets", anchor_label, latitude, longitude,
        "prediction-markets", "macro-political-risk", keywords, related_layers, color=color,
    )
    source["dataSource"]["format"] = "kalshi-markets"
    source["dataSource"]["pollInterval"] = 300000
    source["rendering"]["maxEntities"] = 100
    source["x-wwv-source"]["license"] = "Kalshi public market-data API; market content rights remain with Kalshi"
    return source

NEWS_AND_TRADING_SOURCES.append(kalshi_source(
    'earth.kalshi-fed-rate-markets', 'Kalshi Federal Reserve Rate Markets',
    'Live CFTC-regulated probabilities, spreads, turnover, open interest, key probability levels, and MSA for federal funds rate outcomes.', 'KXFED',
    'Washington monetary-policy center', 38.897, -77.036,
    ['Federal-Reserve', 'interest-rates', 'monetary-policy', 'prediction-markets'], ['earth.fed-monetary-policy', 'earth.keylevels-treasury-tlt'],
))
def forexfactory_calendar_source():
    source = rss_news_source(
        'earth.forexfactory-weekly-calendar', 'ForexFactory Weekly Macro Calendar',
        'Weekly macroeconomic calendar with normalized forecast/actual/previous surprises, impact classification, and scheduled catalyst timing — a payroll/catalyst fallback when BLS or Nasdaq sources are unavailable.',
        'https://nfs.faireconomy.media/ff_calendar_thisweek.xml', 'macro-calendar',
        'New York financial center', 40.706, -74.011,
        'economic', 'macro-economic-calendar',
        ['macro', 'calendar', 'payrolls', 'CPI', 'FOMC', 'catalysts'],
        ['earth.nasdaq-economic-events-today', 'earth.kalshi-fed-rate-markets'],
    )
    source['dataSource']['format'] = 'forexfactory-calendar'
    source['dataSource']['pollInterval'] = 900000  # respectful 15-minute cadence
    source['rendering']['maxEntities'] = 150
    source['x-wwv-source']['license'] = 'faireconomy public calendar XML; event content rights remain with ForexFactory'
    return source

NEWS_AND_TRADING_SOURCES.append(forexfactory_calendar_source())

# The broad KXFED series page is dominated by far-dated meetings and misses
# the immediate FOMC; the event-ticker package pins the nearest decision.
# Refresh the ticker after each meeting passes (2026-12-16 for 26DEC).
NEWS_AND_TRADING_SOURCES.append(kalshi_source(
    'earth.kalshi-dec2026-fed-rate-markets', 'Kalshi December 2026 Fed Rate Markets',
    'Live regulated probabilities for the December 2026 FOMC rate decision, with yes/no pricing, liquidity, open interest, key probability levels, and payroll-reaction context.', 'KXFED',
    'Washington monetary-policy center', 38.897, -77.036,
    ['Federal-Reserve', 'interest-rates', 'FOMC', 'payrolls', 'prediction-markets'], ['earth.kalshi-fed-rate-markets', 'earth.fed-monetary-policy', 'earth.keylevels-treasury-tlt'],
    event_ticker='KXFED-26DEC',
))
NEWS_AND_TRADING_SOURCES.append(kalshi_source(
    'earth.kalshi-us-gdp-markets', 'Kalshi US GDP Prediction Markets',
    'Live regulated GDP growth prediction markets with probability bands, liquidity/open-interest context, and macro correlations.', 'KXGDP',
    'Washington economic statistics center', 38.897, -77.036,
    ['GDP', 'growth', 'macro', 'prediction-markets'], ['earth.worldbank-gdp-growth', 'earth.fred-gdpc1'],
))
NEWS_AND_TRADING_SOURCES.append(kalshi_source(
    'earth.kalshi-us-cpi-markets', 'Kalshi US CPI Prediction Markets',
    'Live regulated consumer-inflation outcome markets with yes/no pricing, open interest, key probability levels, and MSA.', 'KXCPI',
    'Washington inflation statistics center', 38.897, -77.036,
    ['CPI', 'inflation', 'macro', 'prediction-markets'], ['earth.worldbank-inflation-cpi', 'earth.fred-cpilfesl'],
))
NEWS_AND_TRADING_SOURCES.append(kalshi_source(
    'earth.kalshi-core-inflation-markets', 'Kalshi Core Inflation Prediction Markets',
    'Live regulated core-CPI inflation markets with probability regimes, spreads, turnover, and policy-rate correlations.', 'KXCPICOREYOY',
    'Washington inflation statistics center', 38.897, -77.036,
    ['core-CPI', 'inflation', 'Federal-Reserve', 'prediction-markets'], ['earth.kalshi-fed-rate-markets', 'earth.worldbank-inflation-cpi'],
))
NEWS_AND_TRADING_SOURCES.append(kalshi_source(
    'earth.kalshi-sahm-recession-markets', 'Kalshi Sahm Rule Recession Markets',
    'Live Sahm-rule recession-trigger prediction markets with probability levels, liquidity, turnover, and labor-cycle correlations.', 'KXSAHM',
    'Washington recession-risk monitoring center', 38.897, -77.036,
    ['recession', 'Sahm-rule', 'labor-market', 'prediction-markets'], ['earth.polymarket-recession-watch', 'earth.fred-unrate'],
))
NEWS_AND_TRADING_SOURCES.append(kalshi_source(
    'earth.kalshi-treasury-cash-markets', 'Kalshi Treasury Cash Balance Markets',
    'Live US Treasury General Account outcome markets with liquidity/open-interest positioning and fiscal-liquidity correlations.', 'KXTGAW',
    'Washington Treasury funding center', 38.897, -77.036,
    ['Treasury', 'TGA', 'fiscal-liquidity', 'prediction-markets'], ['earth.keylevels-treasury-tlt', 'earth.fred-gdpc1'],
))
NEWS_AND_TRADING_SOURCES.append(kalshi_source(
    'earth.kalshi-bitcoin-markets', 'Kalshi Bitcoin Prediction Markets',
    'Live regulated Bitcoin price-range prediction markets with probability key levels, spreads, turnover, and crypto correlations.', 'KXBTC',
    'New York digital-asset market center', 40.706, -74.011,
    ['Bitcoin', 'crypto', 'price-ranges', 'prediction-markets'], ['earth.keylevels-bitcoin', 'earth.options-bitcoin-ibit', 'earth.polymarket-crypto-etf-flow-markets'],
))
NEWS_AND_TRADING_SOURCES.append(kalshi_source(
    'earth.kalshi-ethereum-markets', 'Kalshi Ethereum Prediction Markets',
    'Live regulated Ethereum price-outcome markets with probability key levels, spreads, turnover, and crypto correlations.', 'KXETH',
    'New York digital-asset market center', 40.706, -74.011,
    ['Ethereum', 'crypto', 'price-outcomes', 'prediction-markets'], ['earth.keylevels-ethereum-etha', 'earth.options-ethereum-etha', 'earth.polymarket-crypto-etf-flow-markets'],
))
NEWS_AND_TRADING_SOURCES.append(kalshi_source(
    'earth.kalshi-us-housing-inventory', 'Kalshi US Housing Inventory Markets',
    'Live regulated housing-inventory prediction markets with probability levels, open interest, and real-estate/rate correlations.', 'KXUSHOMEINVENT',
    'Washington housing-market monitoring center', 38.897, -77.036,
    ['housing', 'real-estate', 'inventory', 'prediction-markets'], ['earth.keylevels-realestate-xlre', 'earth.options-realestate-xlre'],
))
NEWS_AND_TRADING_SOURCES.append(kalshi_source(
    'earth.kalshi-southafrica-gdp', 'Kalshi South Africa GDP Markets',
    'Live South Africa growth prediction markets with probability levels and emerging-market macro correlations.', 'KXSAGDPQOQ',
    'Johannesburg macroeconomic center', -26.204, 28.047,
    ['South-Africa', 'GDP', 'emerging-markets', 'prediction-markets'], ['earth.moneyweb-southafrica-markets', 'earth.worldbank-gdp-growth'],
))
NEWS_AND_TRADING_SOURCES.append(kalshi_source(
    'earth.kalshi-pce-inflation-markets', 'Kalshi PCE Inflation Markets',
    'Live regulated headline-PCE inflation markets with probability levels, spreads, turnover, and policy-rate correlations.', 'KXPCEHEAD',
    'Washington inflation statistics center', 38.897, -77.036,
    ['PCE', 'inflation', 'Federal-Reserve', 'prediction-markets'], ['earth.kalshi-fed-rate-markets', 'earth.worldbank-inflation-cpi'],
))
NEWS_AND_TRADING_SOURCES.append(kalshi_source(
    'earth.kalshi-monthly-cpi-markets', 'Kalshi Monthly CPI Markets',
    'Live regulated month-over-month CPI outcome markets with probability key levels, open interest, and macro correlations.', 'KXECONSTATCPI',
    'Washington inflation statistics center', 38.897, -77.036,
    ['CPI', 'inflation', 'monthly-data', 'prediction-markets'], ['earth.kalshi-us-cpi-markets', 'earth.kalshi-fed-rate-markets'],
))
NEWS_AND_TRADING_SOURCES.append(kalshi_source(
    'earth.kalshi-monthly-core-cpi-markets', 'Kalshi Monthly Core CPI Markets',
    'Live regulated month-over-month core-CPI markets with probability regimes, spreads, and policy-rate correlations.', 'KXECONSTATCPICORE',
    'Washington inflation statistics center', 38.897, -77.036,
    ['core-CPI', 'inflation', 'monthly-data', 'prediction-markets'], ['earth.kalshi-core-inflation-markets', 'earth.kalshi-fed-rate-markets'],
))
NEWS_AND_TRADING_SOURCES.append(kalshi_source(
    'earth.kalshi-japan-inflation-markets', 'Kalshi Japan Inflation Markets',
    'Live Japan annual-inflation prediction markets with probability levels, yen/rate correlations, and open-interest context.', 'KXJPNCPIYOY',
    'Tokyo macroeconomic center', 35.682, 139.769,
    ['Japan', 'inflation', 'yen', 'prediction-markets'], ['earth.bank-of-japan-japanese-news', 'earth.keylevels-dollar-yen'],
))
NEWS_AND_TRADING_SOURCES.append(kalshi_source(
    'earth.kalshi-housing-starts-markets', 'Kalshi Housing Starts Markets',
    'Live regulated US housing-starts prediction markets with probability levels, open interest, and real-estate/rate correlations.', 'KXHOUSINGSTART',
    'Washington housing-market monitoring center', 38.897, -77.036,
    ['housing-starts', 'construction', 'real-estate', 'prediction-markets'], ['earth.kalshi-us-housing-inventory', 'earth.keylevels-realestate-xlre'],
))
NEWS_AND_TRADING_SOURCES.append(kalshi_source(
    'earth.kalshi-alaska-crude-markets', 'Kalshi Alaska Crude Production Markets',
    'Live Alaska crude-oil production prediction markets with probability levels and energy-supply correlations.', 'KXAKCRUDEOIL',
    'Alaska energy production center', 61.218, -149.9,
    ['Alaska', 'crude-oil', 'production', 'prediction-markets'], ['earth.keylevels-wti-crude', 'earth.oilprice-energy-news'],
))
NEWS_AND_TRADING_SOURCES.append(kalshi_source(
    'earth.kalshi-newmexico-crude-markets', 'Kalshi New Mexico Crude Production Markets',
    'Live New Mexico crude-oil production prediction markets with probability levels and shale-supply correlations.', 'KXNMCOIL',
    'New Mexico energy production center', 35.687, -105.938,
    ['New-Mexico', 'crude-oil', 'shale', 'prediction-markets'], ['earth.keylevels-wti-crude', 'earth.oilprice-energy-news'],
))
NEWS_AND_TRADING_SOURCES.append(kalshi_source(
    'earth.kalshi-newyork-gasoline-markets', 'Kalshi New York Gasoline Price Markets',
    'Live New York gasoline-price prediction markets with probability levels, consumer-inflation correlations, and energy-risk context.', 'KXAAAGASCDNY',
    'New York fuel-market center', 40.706, -74.011,
    ['New-York', 'gasoline', 'fuel-prices', 'prediction-markets'], ['earth.keylevels-gasoline', 'earth.oilprice-energy-news'],
))
NEWS_AND_TRADING_SOURCES.append(kalshi_source(
    'earth.kalshi-texas-gasoline-markets', 'Kalshi Texas Gasoline Price Markets',
    'Live Texas gasoline-price prediction markets with probability levels, consumer-inflation correlations, and energy-risk context.', 'KXAAAGASMTX',
    'Texas fuel-market center', 30.267, -97.743,
    ['Texas', 'gasoline', 'fuel-prices', 'prediction-markets'], ['earth.keylevels-gasoline', 'earth.oilprice-energy-news'],
))
NEWS_AND_TRADING_SOURCES.append(polymarket_source(
    'earth.polymarket-interest-rate-risk', 'Polymarket Interest Rate Risk Markets',
    'Live interest-rate outcome markets with crowd probabilities, spreads, liquidity, key probability levels, MSA, and bond-market correlations.', 131,
    'Washington rates-risk monitoring center', 38.897, -77.036,
    ['interest-rates', 'bonds', 'central-banks', 'prediction-markets'], ['earth.kalshi-fed-rate-markets', 'earth.keylevels-treasury-tlt'],
))
NEWS_AND_TRADING_SOURCES.append(polymarket_source(
    'earth.polymarket-global-recession-risk', 'Polymarket Global Recession Risk Markets',
    'Live country and global recession-timing markets with probability levels, turnover, and macro-cycle correlations.', 100201,
    'Washington recession-risk monitoring center', 38.897, -77.036,
    ['recession', 'global-growth', 'business-cycle', 'prediction-markets'], ['earth.polymarket-recession-watch', 'earth.kalshi-sahm-recession-markets'],
))
NEWS_AND_TRADING_SOURCES.append(polymarket_source(
    'earth.polymarket-sp500-event-risk', 'Polymarket S&P 500 Event Risk Markets',
    'Live equity-index and cross-asset performance prediction markets tied to S&P 500 event risk, volatility, and positioning.', 102849,
    'New York equity-index center', 40.706, -74.011,
    ['SP500', 'equities', 'event-risk', 'prediction-markets'], ['earth.keylevels-etf-spy', 'earth.options-sp500-spy'],
))
NEWS_AND_TRADING_SOURCES.append(polymarket_source(
    'earth.polymarket-gold-price-risk', 'Polymarket Gold Price Risk Markets',
    'Live COMEX gold price prediction markets with probability key levels, spread/liquidity context, and metals correlations.', 103264,
    'New York metals market center', 40.706, -74.011,
    ['gold', 'COMEX', 'metals', 'prediction-markets'], ['earth.keylevels-etf-gld', 'earth.options-gold-gld'],
))
NEWS_AND_TRADING_SOURCES.append(polymarket_source(
    'earth.polymarket-fed-leadership-risk', 'Polymarket Fed Leadership Risk Markets',
    'Live Federal Reserve leadership and policy-governance prediction markets with probability levels and rates correlations.', 103339,
    'Washington monetary-policy center', 38.897, -77.036,
    ['Federal-Reserve', 'Fed-Chair', 'policy-risk', 'prediction-markets'], ['earth.fed-monetary-policy', 'earth.kalshi-fed-rate-markets'],
))
NEWS_AND_TRADING_SOURCES.append(polymarket_source(
    'earth.polymarket-tariff-trade-risk', 'Polymarket Tariff & Trade Risk Markets',
    'Live tariff and trade-policy outcome markets with probability levels, commodity/industrial correlations, and policy-risk context.', 101737,
    'Washington trade-policy center', 38.897, -77.036,
    ['tariffs', 'trade-policy', 'Section-232', 'prediction-markets'], ['earth.ustr-trade-releases', 'earth.keylevels-copper'],
))
NEWS_AND_TRADING_SOURCES.append(polymarket_source(
    'earth.polymarket-world-affairs-risk', 'Polymarket World Affairs Risk Markets',
    'Live world-leadership and geopolitical-event prediction markets with probability levels, liquidity, turnover, and sovereign-risk correlations.', 366,
    'Washington geopolitical policy center', 38.897, -77.036,
    ['geopolitics', 'world-affairs', 'sovereign-risk', 'prediction-markets'], ['earth.polymarket-international-affairs', 'earth.worldbank-statements'],
))
NEWS_AND_TRADING_SOURCES.append(polymarket_source(
    'earth.polymarket-iran-conflict-risk', 'Polymarket Iran Conflict Risk Markets',
    'Live Iran conflict and escalation prediction markets with probability levels, oil/chokepoint correlations, and geopolitical-risk context.', 104010,
    'Washington geopolitical policy center', 38.897, -77.036,
    ['Iran', 'conflict-risk', 'oil', 'prediction-markets'], ['earth.keylevels-wti-crude', 'earth.oilprice-energy-news'],
))

def treasury_fiscal_source(id_, name, description, dataset_kind, endpoint, keywords,
                           related_layers, color="#f59e0b"):
    url = ("https://api.fiscaldata.treasury.gov/services/api/fiscal_service/" + endpoint)
    source = rss_news_source(
        id_, name, description, url, "fiscal-markets", "US Treasury Washington DC", 38.897, -77.036,
        "treasury-fiscal", "rates-sovereign-liquidity", keywords, related_layers, color=color,
    )
    source["dataSource"]["format"] = "treasury-fiscal"
    source["dataSource"]["pollInterval"] = 3600000
    source["rendering"]["maxEntities"] = 150
    source["x-wwv-source"]["datasetKind"] = dataset_kind
    source["x-wwv-source"]["license"] = "US Treasury Fiscal Data public API; US government work/public data terms"
    return source

NEWS_AND_TRADING_SOURCES.append(treasury_fiscal_source(
    'earth.treasury-debt-to-penny', 'US Treasury Debt to the Penny',
    'Daily official US public debt outstanding, debt held by the public, intragovernmental holdings, key fiscal levels, MSA, and sovereign-liquidity correlations.', 'debt', 'v2/accounting/od/debt_to_penny?sort=-record_date&page%5Bsize%5D=60',
    ['Treasury', 'debt', 'deficit', 'sovereign-liquidity'], ['earth.worldbank-government-debt', 'earth.keylevels-treasury-tlt'],
))
NEWS_AND_TRADING_SOURCES.append(treasury_fiscal_source(
    'earth.treasury-average-interest-rates', 'US Treasury Average Interest Rates',
    'Official average interest rates across Treasury securities with rate key levels, MSA, debt-cost context, and rates correlations.', 'avg-rate', 'v2/accounting/od/avg_interest_rates?sort=-record_date&page%5Bsize%5D=100',
    ['Treasury', 'interest-rates', 'debt-cost', 'bonds'], ['earth.kalshi-fed-rate-markets', 'earth.keylevels-treasury-tlt'],
))
NEWS_AND_TRADING_SOURCES.append(treasury_fiscal_source(
    'earth.treasury-interest-expense', 'US Treasury Interest Expense',
    'Official monthly and fiscal-year interest expense by security type with fiscal-cost levels, MSA, and sovereign-debt correlations.', 'interest-expense', 'v2/accounting/od/interest_expense?sort=-record_date&page%5Bsize%5D=100',
    ['Treasury', 'interest-expense', 'fiscal-risk', 'debt'], ['earth.treasury-debt-to-penny', 'earth.worldbank-government-debt'],
))
NEWS_AND_TRADING_SOURCES.append(treasury_fiscal_source(
    'earth.treasury-tga-cash-balance', 'Treasury TGA Operating Cash Balance',
    'Daily Treasury General Account opening/closing balances with liquidity key levels, MSA, and rates/fiscal-flow correlations.', 'tga-balance', 'v1/accounting/dts/operating_cash_balance?sort=-record_date&page%5Bsize%5D=100',
    ['Treasury', 'TGA', 'liquidity', 'fiscal-flows'], ['earth.kalshi-treasury-cash-markets', 'earth.keylevels-treasury-tlt'],
))
NEWS_AND_TRADING_SOURCES.append(treasury_fiscal_source(
    'earth.treasury-tga-cash-flows', 'Treasury TGA Deposits & Withdrawals',
    'Daily Treasury General Account deposit/withdrawal categories with same-day/month/fiscal-year flows, liquidity levels, MSA, and fiscal correlations.', 'tga-flow', 'v1/accounting/dts/deposits_withdrawals_operating_cash?sort=-record_date&page%5Bsize%5D=150',
    ['Treasury', 'TGA', 'government-flows', 'liquidity'], ['earth.treasury-tga-cash-balance', 'earth.kalshi-treasury-cash-markets'],
))
NEWS_AND_TRADING_SOURCES.append(treasury_fiscal_source(
    'earth.treasury-exchange-rate-references', 'Treasury Exchange Rate References',
    'Official Treasury foreign-exchange reference rates by country/currency with key levels, MSA, and FX/macro correlations.', 'fx', 'v1/accounting/od/rates_of_exchange?sort=-record_date&page%5Bsize%5D=300',
    ['Treasury', 'FX', 'exchange-rates', 'macro'], ['earth.keylevels-euro-usd', 'earth.keylevels-dollar-yen', 'earth.kalshi-us-cpi-markets'],
))
NEWS_AND_TRADING_SOURCES.append(treasury_fiscal_source(
    'earth.treasury-upcoming-auctions', 'Treasury Upcoming Auctions',
    'Official upcoming Treasury auction schedule with security terms, offering amounts, key financing levels, MSA, and rates-market correlations.', 'upcoming-auction', 'v1/accounting/od/upcoming_auctions?sort=-auction_date&page%5Bsize%5D=100',
    ['Treasury', 'auctions', 'bonds', 'rates'], ['earth.keylevels-treasury-tlt', 'earth.kalshi-fed-rate-markets'],
))
NEWS_AND_TRADING_SOURCES.append(treasury_fiscal_source(
    'earth.treasury-auction-results', 'Treasury Auction Results',
    'Official Treasury auction results with bid-to-cover, accepted/tendered demand, yields/prices, key financing levels, MSA, and rates correlations.', 'auction-result', 'v1/accounting/od/auctions_query?sort=-auction_date&page%5Bsize%5D=100',
    ['Treasury', 'auction-results', 'bond-demand', 'rates'], ['earth.treasury-upcoming-auctions', 'earth.keylevels-treasury-tlt'],
))


NEWS_AND_TRADING_SOURCES.extend([
    treasury_fiscal_source('earth.treasury-dts-public-debt-transactions','Treasury Daily Public Debt Transactions','Daily Treasury public-debt issues/redemptions by security market and type with same-day/month/fiscal-year financing flows, debt-market key levels, MSA, and rates correlations.','dts-debt-transactions','v1/accounting/dts/public_debt_transactions?sort=-record_date&page%5Bsize%5D=150',['Treasury','public-debt','issuance','redemptions'],['earth.treasury-debt-to-penny','earth.treasury-auction-results','earth.keylevels-treasury-tlt']),
    treasury_fiscal_source('earth.treasury-dts-cash-basis-adjustments','Treasury Cash-Basis Debt Adjustments','Daily adjustment of Treasury public-debt transactions to cash-basis financing with official same-day/month/fiscal-year amounts, liquidity key levels, MSA, and fiscal-flow correlations.','dts-cash-adjustments','v1/accounting/dts/adjustment_public_debt_transactions_cash_basis?sort=-record_date&page%5Bsize%5D=150',['Treasury','cash-basis','debt-financing','liquidity'],['earth.treasury-dts-public-debt-transactions','earth.treasury-tga-cash-flows']),
    treasury_fiscal_source('earth.treasury-dts-debt-subject-limit','Treasury Daily Debt Subject to Limit','Daily official Treasury debt subject to statutory limit by debt category with opening/closing balances, debt-capacity key levels, MSA, and sovereign-risk correlations.','dts-debt-limit','v1/accounting/dts/debt_subject_to_limit?sort=-record_date&page%5Bsize%5D=80',['Treasury','debt-limit','sovereign-risk','liquidity'],['earth.treasury-debt-to-penny','earth.treasury-mspd-statutory-debt-limit','earth.polymarket-us-political-risk']),
    treasury_fiscal_source('earth.treasury-dts-tax-transfers','Treasury Interagency Tax Transfers','Daily inter-agency tax transfer classifications with same-day/month/fiscal-year fiscal flows, liquidity key levels, MSA, and Treasury cash correlations.','dts-tax-transfers','v1/accounting/dts/inter_agency_tax_transfers?sort=-record_date&page%5Bsize%5D=100',['Treasury','tax-transfers','fiscal-flows','liquidity'],['earth.treasury-tga-cash-flows','earth.treasury-monthly-receipts']),
    treasury_fiscal_source('earth.treasury-dts-income-tax-refunds','Treasury Income Tax Refunds Issued','Daily individual and business tax-refund flows with same-day/month/fiscal-year amounts, liquidity key levels, MSA, and consumer/fiscal correlations.','dts-tax-refunds','v1/accounting/dts/income_tax_refunds_issued?sort=-record_date&page%5Bsize%5D=100',['Treasury','tax-refunds','consumers','fiscal-flows'],['earth.treasury-tga-cash-flows','earth.fred-gfdegdq188s','earth.keylevels-discretionary-xly']),
    treasury_fiscal_source('earth.treasury-mspd-securities-outstanding','Treasury Securities Outstanding Summary','Monthly official Treasury securities outstanding by marketability and security class with public/intragovernmental/total amounts, sovereign-debt key levels, MSA, and rates correlations.','mspd-summary','v1/debt/mspd/mspd_table_1?sort=-record_date&page%5Bsize%5D=100',['Treasury','securities-outstanding','sovereign-debt','rates'],['earth.treasury-debt-to-penny','earth.treasury-mspd-marketable-securities','earth.keylevels-treasury-tlt']),
    treasury_fiscal_source('earth.treasury-mspd-statutory-debt-limit','Treasury Statutory Debt Limit','Monthly official statutory-debt-limit accounting with public/intragovernmental/total debt, debt-capacity key levels, MSA, and sovereign-risk correlations.','mspd-debt-limit','v1/debt/mspd/mspd_table_2?sort=-record_date&page%5Bsize%5D=80',['Treasury','statutory-debt-limit','sovereign-risk','debt-ceiling'],['earth.treasury-dts-debt-subject-limit','earth.treasury-debt-to-penny','earth.polymarket-us-political-risk']),
    treasury_fiscal_source('earth.treasury-mspd-marketable-securities','Treasury Marketable Securities Detail','Monthly CUSIP-level marketable Treasury security detail with rates/yields, issue/maturity dates, issued/outstanding/redeemed amounts, rates key levels, MSA, and bond-market correlations.','mspd-marketable','v1/debt/mspd/mspd_table_3_market?sort=-record_date&page%5Bsize%5D=150',['Treasury','marketable-securities','bonds','rates'],['earth.treasury-mspd-securities-outstanding','earth.treasury-auction-results','earth.keylevels-treasury-tlt']),
    treasury_fiscal_source('earth.treasury-mspd-nonmarketable-securities','Treasury Nonmarketable Securities Detail','Monthly nonmarketable Treasury security detail with issuance/redemption/outstanding amounts, maturity structure, sovereign-debt key levels, MSA, and fiscal correlations.','mspd-nonmarketable','v1/debt/mspd/mspd_table_3_nonmarket?sort=-record_date&page%5Bsize%5D=150',['Treasury','nonmarketable-securities','sovereign-debt','intragovernmental'],['earth.treasury-mspd-securities-outstanding','earth.treasury-mspd-statutory-debt-limit']),
    treasury_fiscal_source('earth.treasury-mspd-stripped-securities','Treasury Stripped Securities','Monthly Treasury STRIPS holdings by CUSIP with stripped/unstripped/reconstituted amounts, rates key levels, MSA, and bond-market correlations.','mspd-strips','v1/debt/mspd/mspd_table_5?sort=-record_date&page%5Bsize%5D=150',['Treasury','STRIPS','bonds','rates'],['earth.treasury-mspd-marketable-securities','earth.keylevels-treasury-tlt']),
    treasury_fiscal_source('earth.treasury-federal-debt-daily-activity','Federal Debt Daily Activity','Daily federal-debt principal borrowings/repayments and interest/amortization activity across public and intragovernmental debt with financing key levels, MSA, and rates correlations.','fed-debt-daily-activity','v1/accounting/od/schedules_fed_debt_daily_activity?sort=-record_date&page%5Bsize%5D=80',['Treasury','federal-debt','financing-flows','interest'],['earth.treasury-dts-public-debt-transactions','earth.treasury-federal-debt-daily-summary']),
    treasury_fiscal_source('earth.treasury-federal-debt-daily-summary','Federal Debt Daily Summary','Daily principal, accrued interest, and unamortized balances for public and intragovernmental federal debt with sovereign-debt key levels, MSA, and rates correlations.','fed-debt-daily-summary','v1/accounting/od/schedules_fed_debt_daily_summary?sort=-record_date&page%5Bsize%5D=60',['Treasury','federal-debt','debt-balances','rates'],['earth.treasury-debt-to-penny','earth.treasury-federal-debt-daily-activity']),
    treasury_fiscal_source('earth.treasury-monthly-budget-summary','US Monthly Budget Summary','Monthly official US receipts, outlays, and deficit/surplus summary with fiscal key levels, MSA, and macro/sovereign-risk correlations.','mts-summary','v1/accounting/mts/mts_table_1?sort=-record_date&page%5Bsize%5D=100',['Treasury','budget','deficit','macro'],['earth.fred-fgdef','earth.treasury-monthly-receipts','earth.treasury-monthly-outlays']),
    treasury_fiscal_source('earth.treasury-monthly-receipts','US Monthly Government Receipts','Monthly official US government receipt categories with current/fiscal-year amounts, fiscal key levels, MSA, and macro correlations.','mts-receipts','v1/accounting/mts/mts_table_4?sort=-record_date&page%5Bsize%5D=150',['Treasury','receipts','taxes','macro'],['earth.treasury-monthly-budget-summary','earth.treasury-dts-income-tax-refunds']),
    treasury_fiscal_source('earth.treasury-monthly-outlays','US Monthly Government Outlays','Monthly official US government outlay categories with current/fiscal-year spending, fiscal key levels, MSA, and macro/sector correlations.','mts-outlays','v1/accounting/mts/mts_table_5?sort=-record_date&page%5Bsize%5D=150',['Treasury','outlays','government-spending','macro'],['earth.treasury-monthly-budget-summary','earth.fred-fgexpnd']),
    treasury_fiscal_source('earth.treasury-monthly-financing','US Monthly Budget Financing','Monthly official means of financing the federal deficit or deploying surplus with Treasury borrowing/investment flows, financing key levels, MSA, and rates correlations.','mts-financing','v1/accounting/mts/mts_table_6?sort=-record_date&page%5Bsize%5D=150',['Treasury','budget-financing','borrowing','rates'],['earth.treasury-monthly-budget-summary','earth.treasury-dts-public-debt-transactions']),
    treasury_fiscal_source('earth.treasury-agency-investments','Federal Agency Securities Investments','Monthly investments of federal government accounts in federal securities with account balances and transaction flows, fiscal key levels, MSA, and debt correlations.','mts-agency-investments','v1/accounting/mts/mts_table_6d?sort=-record_date&page%5Bsize%5D=150',['Treasury','agency-investments','federal-securities','debt'],['earth.treasury-monthly-financing','earth.treasury-mspd-nonmarketable-securities']),
    treasury_fiscal_source('earth.treasury-receipts-by-department','Treasury Receipts by Department','Official Treasury receipt line items by department and account with fiscal-revenue key levels, MSA, and government-flow correlations.','receipts-department','v1/accounting/od/receipts_by_department?sort=-record_date&page%5Bsize%5D=150',['Treasury','department-receipts','taxes','government-flows'],['earth.treasury-monthly-receipts','earth.treasury-tga-cash-flows']),
    treasury_fiscal_source('earth.treasury-historical-debt-outstanding','US Historical Federal Debt Outstanding','Official long-run US federal debt outstanding observations with historical fiscal key levels, MSA, and sovereign-risk correlations.','historical-debt','v2/accounting/od/debt_outstanding?sort=-record_date&page%5Bsize%5D=100',['Treasury','historical-debt','sovereign-risk','long-term'],['earth.treasury-debt-to-penny','earth.fred-gfdegdq188s']),
])

NEWS_AND_TRADING_SOURCES.append(treasury_fiscal_source(
    'earth.openfda-drug-applications', 'FDA Drug Applications & Approvals',
    'Official Drugs@FDA applications and latest submission actions with approval status, sponsor, product, review priority, regulatory-catalyst MSA, and healthcare correlations.', 'drug-application', 'drug/drugsfda.json?limit=100&sort=submissions.submission_status_date:desc',
    ['FDA', 'drug-approvals', 'healthcare', 'regulatory-catalyst'], ['earth.openfda-drug-enforcement', 'earth.federal-register-fda', 'earth.fda-press-releases'],
))
NEWS_AND_TRADING_SOURCES[-1]['dataSource']['url']='https://api.fda.gov/drug/drugsfda.json?limit=100&sort=submissions.submission_status_date%3Adesc'
NEWS_AND_TRADING_SOURCES[-1]['dataSource']['format']='openfda-regulatory'
NEWS_AND_TRADING_SOURCES[-1]['x-wwv-source']['license']='openFDA public API; FDA/public government data terms'
NEWS_AND_TRADING_SOURCES.append(treasury_fiscal_source(
    'earth.openfda-device-510k-clearances', 'FDA Device 510(k) Clearances',
    'Official FDA 510(k) medical-device clearance decisions with applicant, device, product code, advisory committee, regulatory-catalyst MSA, and medtech correlations.', 'device-510k', 'device/510k.json?limit=100&sort=decision_date:desc',
    ['FDA', 'medical-devices', 'medtech', 'regulatory-catalyst'], ['earth.openfda-device-enforcement', 'earth.federal-register-fda', 'earth.fda-medwatch'],
))
NEWS_AND_TRADING_SOURCES[-1]['dataSource']['url']='https://api.fda.gov/device/510k.json?limit=100&sort=decision_date%3Adesc'
NEWS_AND_TRADING_SOURCES[-1]['dataSource']['format']='openfda-regulatory'
NEWS_AND_TRADING_SOURCES[-1]['x-wwv-source']['license']='openFDA public API; FDA/public government data terms'
NEWS_AND_TRADING_SOURCES.append(treasury_fiscal_source(
    'earth.openfda-device-pma-decisions', 'FDA Device PMA Decisions',
    'Official FDA premarket-approval device decisions and supplements with applicant, trade/generic product names, review pathway, expedited flags, regulatory-catalyst MSA, and medtech correlations.', 'device-pma', 'device/pma.json?limit=100&sort=decision_date:desc',
    ['FDA', 'PMA', 'medical-devices', 'regulatory-catalyst'], ['earth.openfda-device-510k-clearances', 'earth.openfda-device-enforcement', 'earth.federal-register-fda'],
))
NEWS_AND_TRADING_SOURCES[-1]['dataSource']['url']='https://api.fda.gov/device/pma.json?limit=100&sort=decision_date%3Adesc'
NEWS_AND_TRADING_SOURCES[-1]['dataSource']['format']='openfda-regulatory'
NEWS_AND_TRADING_SOURCES[-1]['x-wwv-source']['license']='openFDA public API; FDA/public government data terms'


def clinicaltrials_source(id_, name, term, therapeutic_area, phase, keywords, related_layers, color="#c084fc"):
    encoded_term=term.replace(' ','%20')
    url=(f"https://clinicaltrials.gov/api/v2/studies?query.term={encoded_term}&filter.overallStatus=RECRUITING&"
         f"filter.advanced=AREA%5BPhase%5D{phase}&pageSize=100&format=json")
    source = rss_news_source(
        id_, name,
        f"ClinicalTrials.gov {therapeutic_area} {phase} recruiting studies with sponsor, enrollment, intervention, completion timing, FDA-regulated flags, results status, biotech-catalyst key levels, MSA, and healthcare correlations.",
        url, "clinical-trials", "US National Library of Medicine Bethesda", 39.003, -77.101,
        "clinicaltrials-study", "healthcare-biotech", keywords, related_layers, color=color,
    )
    source["dataSource"]["format"] = "clinicaltrials-study"
    source["dataSource"]["pollInterval"] = 21600000
    source["rendering"]["maxEntities"] = 100
    source["x-wwv-source"]["therapeuticArea"] = therapeutic_area
    source["x-wwv-source"]["license"] = "ClinicalTrials.gov public API; US National Library of Medicine public data terms"
    return source

NEWS_AND_TRADING_SOURCES.extend([
    clinicaltrials_source('earth.clinicaltrials-oncology-phase3', 'ClinicalTrials Oncology Phase 3 Catalysts', 'oncology', 'oncology', 'PHASE3', ['oncology','clinical-trials','biotech'], ['earth.openfda-drug-applications','earth.openfda-drug-enforcement','earth.fda-press-releases']),
    clinicaltrials_source('earth.clinicaltrials-oncology-phase2', 'ClinicalTrials Oncology Phase 2 Pipeline', 'oncology', 'oncology', 'PHASE2', ['oncology','clinical-trials','biotech-pipeline'], ['earth.clinicaltrials-oncology-phase3','earth.openfda-drug-applications','earth.federal-register-fda']),
    clinicaltrials_source('earth.clinicaltrials-cardiovascular-phase3', 'ClinicalTrials Cardiovascular Phase 3 Catalysts', 'cardiovascular', 'cardiovascular disease', 'PHASE3', ['cardiovascular','clinical-trials','biotech'], ['earth.clinicaltrials-oncology-phase3','earth.openfda-drug-applications','earth.who-health-emergencies-news']),
    clinicaltrials_source('earth.clinicaltrials-neurology-phase3', 'ClinicalTrials Neurology Phase 3 Catalysts', 'neurology', 'neurology', 'PHASE3', ['neurology','clinical-trials','biotech'], ['earth.clinicaltrials-oncology-phase3','earth.openfda-drug-applications','earth.fda-medwatch']),
    clinicaltrials_source('earth.clinicaltrials-infectious-phase3', 'ClinicalTrials Infectious Disease Phase 3 Catalysts', 'infectious disease', 'infectious disease', 'PHASE3', ['infectious-disease','clinical-trials','vaccines'], ['earth.who-health-emergencies-news','earth.cdc-health-security-news','earth.clinicaltrials-oncology-phase3']),
    clinicaltrials_source('earth.clinicaltrials-metabolic-phase3', 'ClinicalTrials Metabolic Phase 3 Catalysts', 'metabolic OR endocrine', 'metabolic/endocrine disease', 'PHASE3', ['metabolic','endocrine','clinical-trials'], ['earth.clinicaltrials-cardiovascular-phase3','earth.openfda-drug-applications','earth.federal-register-fda']),
    clinicaltrials_source('earth.clinicaltrials-immunology-phase3', 'ClinicalTrials Immunology Phase 3 Catalysts', 'immunology OR autoimmune', 'immunology/autoimmune disease', 'PHASE3', ['immunology','autoimmune','clinical-trials'], ['earth.clinicaltrials-oncology-phase3','earth.openfda-drug-applications','earth.openfda-drug-enforcement']),
    clinicaltrials_source('earth.clinicaltrials-rare-disease-phase2', 'ClinicalTrials Rare Disease Phase 2 Pipeline', 'rare disease', 'rare disease', 'PHASE2', ['rare-disease','orphan-drugs','clinical-trials'], ['earth.openfda-drug-applications','earth.clinicaltrials-oncology-phase2','earth.federal-register-fda']),
    clinicaltrials_source('earth.clinicaltrials-gene-therapy-phase2', 'ClinicalTrials Gene Therapy Phase 2 Pipeline', 'gene therapy', 'gene/cell therapy', 'PHASE2', ['gene-therapy','cell-therapy','clinical-trials'], ['earth.clinicaltrials-rare-disease-phase2','earth.openfda-drug-applications','earth.fda-press-releases']),
    clinicaltrials_source('earth.clinicaltrials-vaccine-phase3', 'ClinicalTrials Vaccine Phase 3 Catalysts', 'vaccine', 'vaccines', 'PHASE3', ['vaccines','immunization','clinical-trials'], ['earth.who-health-emergencies-news','earth.cdc-health-security-news','earth.openfda-drug-applications']),
    clinicaltrials_source('earth.clinicaltrials-respiratory-phase3', 'ClinicalTrials Respiratory Phase 3 Catalysts', 'respiratory', 'respiratory disease', 'PHASE3', ['respiratory','clinical-trials','biotech'], ['earth.clinicaltrials-infectious-phase3','earth.openfda-drug-applications','earth.who-health-emergencies-news']),
    clinicaltrials_source('earth.clinicaltrials-hematology-phase3', 'ClinicalTrials Hematology Phase 3 Catalysts', 'hematology OR blood disorder', 'hematology/blood disorders', 'PHASE3', ['hematology','blood-disorders','clinical-trials'], ['earth.clinicaltrials-oncology-phase3','earth.openfda-drug-applications','earth.federal-register-fda']),
])

def ecb_sdw_source(id_, name, description, dataflow_key, series_label, keywords,
                   related_layers, color="#0ea5e9", unit="percent"):
    url = ("https://data-api.ecb.europa.eu/service/data/" + dataflow_key +
           "?format=jsondata&lastNObservations=24")
    source = rss_news_source(
        id_, name, description, url, "official-rates", "ECB Frankfurt", 50.110, 8.682,
        "ecb-rates", "euro-sovereign-rates", keywords, related_layers, color=color,
    )
    source["dataSource"]["format"] = "ecb-sdw-series"
    source["dataSource"]["pollInterval"] = 3600000
    source["rendering"]["maxEntities"] = 20
    source["x-wwv-source"]["seriesLabel"] = series_label
    source["x-wwv-source"]["seriesUnit"] = unit
    source["x-wwv-source"]["license"] = "ECB Statistical Data Warehouse public data API; ECB data terms apply"
    return source

NEWS_AND_TRADING_SOURCES.append(ecb_sdw_source(
    'earth.ecb-euro-yield-1y', 'ECB Euro AAA Yield Curve 1Y',
    'Official ECB euro-area AAA yield-curve 1-year spot rate with moving averages/MSA, momentum, support/resistance, and rates correlations.', 'YC/B.U2.EUR.4F.G_N_A.SV_C_YM.SR_1Y', 'Euro-area AAA 1Y yield',
    ['ECB', 'euro-rates', '1Y-yield', 'yield-curve'], ['earth.keylevels-euro-usd', 'earth.polymarket-interest-rate-risk'],
))
NEWS_AND_TRADING_SOURCES.append(ecb_sdw_source(
    'earth.ecb-euro-yield-2y', 'ECB Euro AAA Yield Curve 2Y',
    'Official ECB euro-area AAA yield-curve 2-year spot rate with moving averages/MSA, momentum, support/resistance, and front-end rates correlations.', 'YC/B.U2.EUR.4F.G_N_A.SV_C_YM.SR_2Y', 'Euro-area AAA 2Y yield',
    ['ECB', 'euro-rates', '2Y-yield', 'yield-curve'], ['earth.ecb-euro-yield-1y', 'earth.keylevels-euro-usd'],
))
NEWS_AND_TRADING_SOURCES.append(ecb_sdw_source(
    'earth.ecb-euro-yield-5y', 'ECB Euro AAA Yield Curve 5Y',
    'Official ECB euro-area AAA yield-curve 5-year spot rate with moving averages/MSA, momentum, support/resistance, and belly-curve correlations.', 'YC/B.U2.EUR.4F.G_N_A.SV_C_YM.SR_5Y', 'Euro-area AAA 5Y yield',
    ['ECB', 'euro-rates', '5Y-yield', 'yield-curve'], ['earth.ecb-euro-yield-2y', 'earth.ecb-euro-yield-10y'],
))
NEWS_AND_TRADING_SOURCES.append(ecb_sdw_source(
    'earth.ecb-euro-yield-10y', 'ECB Euro AAA Yield Curve 10Y',
    'Official ECB euro-area AAA yield-curve 10-year spot rate with moving averages/MSA, momentum, support/resistance, and benchmark-rates correlations.', 'YC/B.U2.EUR.4F.G_N_A.SV_C_YM.SR_10Y', 'Euro-area AAA 10Y yield',
    ['ECB', 'euro-rates', '10Y-yield', 'yield-curve'], ['earth.keylevels-euro-usd', 'earth.polymarket-interest-rate-risk'],
))
NEWS_AND_TRADING_SOURCES.append(ecb_sdw_source(
    'earth.ecb-euro-yield-30y', 'ECB Euro AAA Yield Curve 30Y',
    'Official ECB euro-area AAA yield-curve 30-year spot rate with moving averages/MSA, momentum, support/resistance, and long-end rates correlations.', 'YC/B.U2.EUR.4F.G_N_A.SV_C_YM.SR_30Y', 'Euro-area AAA 30Y yield',
    ['ECB', 'euro-rates', '30Y-yield', 'yield-curve'], ['earth.ecb-euro-yield-10y', 'earth.keylevels-realestate-xlre'],
))
NEWS_AND_TRADING_SOURCES.append(ecb_sdw_source(
    'earth.ecb-main-refinancing-rate', 'ECB Main Refinancing Rate',
    'Official ECB main refinancing operations policy rate with moving averages/MSA, rate momentum, key levels, and euro-rates correlations.', 'FM/B.U2.EUR.4F.KR.MRR_FR.LEV', 'ECB main refinancing rate',
    ['ECB', 'policy-rate', 'main-refinancing', 'euro-rates'], ['earth.polymarket-interest-rate-risk', 'earth.keylevels-euro-usd'], unit='percent',
))
NEWS_AND_TRADING_SOURCES.append(ecb_sdw_source(
    'earth.ecb-deposit-facility-rate', 'ECB Deposit Facility Rate',
    'Official ECB deposit facility policy rate with moving averages/MSA, rate momentum, key levels, and front-end euro-rates correlations.', 'FM/B.U2.EUR.4F.KR.DFR.LEV', 'ECB deposit facility rate',
    ['ECB', 'policy-rate', 'deposit-facility', 'euro-rates'], ['earth.ecb-main-refinancing-rate', 'earth.ecb-euro-yield-1y'], unit='percent',
))
NEWS_AND_TRADING_SOURCES.append(ecb_sdw_source(
    'earth.ecb-marginal-lending-rate', 'ECB Marginal Lending Rate',
    'Official ECB marginal lending policy rate with moving averages/MSA, rate momentum, key levels, and bank-funding correlations.', 'FM/B.U2.EUR.4F.KR.MLFR.LEV', 'ECB marginal lending rate',
    ['ECB', 'policy-rate', 'marginal-lending', 'bank-funding'], ['earth.ecb-main-refinancing-rate', 'earth.ecb-deposit-facility-rate'], unit='percent',
))
NEWS_AND_TRADING_SOURCES.append(ecb_sdw_source(
    'earth.ecb-eurusd-reference', 'ECB EUR/USD Reference Rate',
    'Official ECB euro/US-dollar reference-rate time series with moving averages/MSA, momentum, support/resistance, and FX correlations.', 'EXR/D.USD.EUR.SP00.A', 'ECB EUR/USD reference rate',
    ['ECB', 'EURUSD', 'FX', 'reference-rate'], ['earth.keylevels-euro-usd', 'earth.kalshi-fed-rate-markets'], unit='USD-per-EUR',
))
NEWS_AND_TRADING_SOURCES.append(ecb_sdw_source(
    'earth.ecb-eurgbp-reference', 'ECB EUR/GBP Reference Rate',
    'Official ECB euro/sterling reference-rate time series with moving averages/MSA, momentum, support/resistance, and FX correlations.', 'EXR/D.GBP.EUR.SP00.A', 'ECB EUR/GBP reference rate',
    ['ECB', 'EURGBP', 'sterling', 'reference-rate'], ['earth.keylevels-gbpusd', 'earth.boe-statistics'], unit='GBP-per-EUR',
))
NEWS_AND_TRADING_SOURCES.append(ecb_sdw_source(
    'earth.ecb-eurjpy-reference', 'ECB EUR/JPY Reference Rate',
    'Official ECB euro/yen reference-rate time series with moving averages/MSA, momentum, support/resistance, and FX correlations.', 'EXR/D.JPY.EUR.SP00.A', 'ECB EUR/JPY reference rate',
    ['ECB', 'EURJPY', 'yen', 'reference-rate'], ['earth.keylevels-eurjpy', 'earth.bank-of-japan-japanese-news'], unit='JPY-per-EUR',
))
NEWS_AND_TRADING_SOURCES.append(ecb_sdw_source(
    'earth.ecb-eurchf-reference', 'ECB EUR/CHF Reference Rate',
    'Official ECB euro/Swiss-franc reference-rate time series with moving averages/MSA, momentum, support/resistance, and safe-haven FX correlations.', 'EXR/D.CHF.EUR.SP00.A', 'ECB EUR/CHF reference rate',
    ['ECB', 'EURCHF', 'Swiss-franc', 'reference-rate'], ['earth.keylevels-usdchf', 'earth.snb-interest-rates'], unit='CHF-per-EUR',
))

def sec_company_facts_source(id_, name, description, cik, ticker, company_name,
                             anchor_label, latitude, longitude, keywords, related_layers,
                             color="#22c55e"):
    url = f"https://data.sec.gov/api/xbrl/companyfacts/CIK{cik}.json"
    source = rss_news_source(
        id_, name, description, url, "corporate-fundamentals", anchor_label, latitude, longitude,
        "company-fundamentals", "equities", keywords, related_layers, color=color,
        headers={"user-agent":"WorldWideView/0.1 market-intelligence-research"},
    )
    source["dataSource"]["format"] = "sec-company-facts"
    source["dataSource"]["pollInterval"] = 86400000
    source["rendering"]["maxEntities"] = 12
    source["x-wwv-source"]["ticker"] = ticker
    source["x-wwv-source"]["companyName"] = company_name
    source["x-wwv-source"]["license"] = "SEC EDGAR public companyfacts API; US government/public filing data"
    return source

def spdr_holdings_source(id_, name, ticker, fund, sector, related_layers):
    source = rss_news_source(
        id_, name,
        f"Official State Street/SPDR daily holdings for {fund} ({ticker}): full constituent weights, concentration metrics, top-ten share, and sector-composition structure parsed directly from the published XLSX.",
        f"https://www.ssga.com/library-content/products/fund-data/etfs/us/holdings-daily-us-en-{ticker.lower()}.xlsx",
        "etf-holdings", "New York financial center", 40.706, -74.011,
        "fund-holdings", sector, [ticker, "holdings", "concentration", "sector-composition"],
        related_layers,
    )
    source["dataSource"]["format"] = "spdr-etf-holdings"
    source["dataSource"]["pollInterval"] = 21600000
    source["rendering"]["maxEntities"] = 600
    source["x-wwv-source"]["license"] = "State Street SPDR published fund holdings XLSX; public fund data"
    return source

NEWS_AND_TRADING_SOURCES.append(spdr_holdings_source(
    'earth.spdr-xlu-holdings', 'SPDR XLU Holdings', 'XLU', 'Utilities Select Sector SPDR', 'utilities', ['earth.keylevels-utilities-xlu', 'earth.options-utilities-xlu'],
))
NEWS_AND_TRADING_SOURCES.append(spdr_holdings_source(
    'earth.spdr-xle-holdings', 'SPDR XLE Holdings', 'XLE', 'Energy Select Sector SPDR', 'energy', ['earth.keylevels-energy-xle', 'earth.options-energy-xle'],
))
NEWS_AND_TRADING_SOURCES.append(spdr_holdings_source(
    'earth.spdr-xlf-holdings', 'SPDR XLF Holdings', 'XLF', 'Financial Select Sector SPDR', 'financials', [],
))
NEWS_AND_TRADING_SOURCES.append(spdr_holdings_source(
    'earth.spdr-xlk-holdings', 'SPDR XLK Holdings', 'XLK', 'Technology Select Sector SPDR', 'technology', [],
))
NEWS_AND_TRADING_SOURCES.append(spdr_holdings_source(
    'earth.spdr-xbi-holdings', 'SPDR XBI Holdings', 'XBI', 'SPDR S&P Biotech', 'biotech', [],
))
NEWS_AND_TRADING_SOURCES.append(spdr_holdings_source(
    'earth.spdr-kre-holdings', 'SPDR KRE Holdings', 'KRE', 'SPDR S&P Regional Banking', 'regional-banks', [],
))
NEWS_AND_TRADING_SOURCES.append(spdr_holdings_source(
    'earth.spdr-xlb-holdings', 'SPDR XLB Holdings', 'XLB', 'Materials Select Sector SPDR', 'materials', ['earth.keylevels-materials-xlb', 'earth.options-materials-xlb'],
))
NEWS_AND_TRADING_SOURCES.append(spdr_holdings_source(
    'earth.spdr-xlc-holdings', 'SPDR XLC Holdings', 'XLC', 'Communication Services Select Sector SPDR', 'communication', ['earth.keylevels-communication-xlc', 'earth.options-communication-xlc'],
))
NEWS_AND_TRADING_SOURCES.append(spdr_holdings_source(
    'earth.spdr-xli-holdings', 'SPDR XLI Holdings', 'XLI', 'Industrials Select Sector SPDR', 'industrials', ['earth.keylevels-industrials-xli', 'earth.options-industrials-xli'],
))
NEWS_AND_TRADING_SOURCES.append(spdr_holdings_source(
    'earth.spdr-xlp-holdings', 'SPDR XLP Holdings', 'XLP', 'Consumer Staples Select Sector SPDR', 'staples', ['earth.keylevels-staples-xlp', 'earth.options-staples-xlp'],
))
NEWS_AND_TRADING_SOURCES.append(spdr_holdings_source(
    'earth.spdr-xlre-holdings', 'SPDR XLRE Holdings', 'XLRE', 'Real Estate Select Sector SPDR', 'real-estate', ['earth.keylevels-realestate-xlre', 'earth.options-realestate-xlre'],
))
NEWS_AND_TRADING_SOURCES.append(spdr_holdings_source(
    'earth.spdr-xlv-holdings', 'SPDR XLV Holdings', 'XLV', 'Health Care Select Sector SPDR', 'healthcare', ['earth.keylevels-healthcare-xlv', 'earth.options-healthcare-xlv'],
))
NEWS_AND_TRADING_SOURCES.append(spdr_holdings_source(
    'earth.spdr-xly-holdings', 'SPDR XLY Holdings', 'XLY', 'Consumer Discretionary Select Sector SPDR', 'discretionary', ['earth.keylevels-discretionary-xly', 'earth.options-discretionary-xly'],
))
# XTH and XWEB are deliberately absent: their canonical SSGA workbook URLs
# serve archived snapshots (XTH as-of 2020-06, XWEB as-of 2024-01) that would
# silently poll stale holdings. Re-add only if State Street restores fresh files.
NEWS_AND_TRADING_SOURCES.append(spdr_holdings_source(
    'earth.spdr-spy-holdings', 'SPDR SPY Holdings', 'SPY', 'SPDR S&P 500', 'broad-market', [],
))
NEWS_AND_TRADING_SOURCES.append(spdr_holdings_source(
    'earth.spdr-dia-holdings', 'SPDR DIA Holdings', 'DIA', 'SPDR Dow Jones Industrial Average', 'broad-market', [],
))
NEWS_AND_TRADING_SOURCES.append(spdr_holdings_source(
    'earth.spdr-mdy-holdings', 'SPDR MDY Holdings', 'MDY', 'SPDR S&P MidCap 400', 'mid-cap', [],
))
NEWS_AND_TRADING_SOURCES.append(spdr_holdings_source(
    'earth.spdr-xop-holdings', 'SPDR XOP Holdings', 'XOP', 'SPDR S&P Oil & Gas Exploration', 'energy', [],
))
NEWS_AND_TRADING_SOURCES.append(spdr_holdings_source(
    'earth.spdr-xme-holdings', 'SPDR XME Holdings', 'XME', 'SPDR S&P Metals & Mining', 'materials', [],
))
NEWS_AND_TRADING_SOURCES.append(spdr_holdings_source(
    'earth.spdr-xrt-holdings', 'SPDR XRT Holdings', 'XRT', 'SPDR S&P Retail', 'retail', [],
))
NEWS_AND_TRADING_SOURCES.append(spdr_holdings_source(
    'earth.spdr-xhb-holdings', 'SPDR XHB Holdings', 'XHB', 'SPDR S&P Homebuilders', 'homebuilders', [],
))
NEWS_AND_TRADING_SOURCES.append(spdr_holdings_source(
    'earth.spdr-xar-holdings', 'SPDR XAR Holdings', 'XAR', 'SPDR S&P Aerospace & Defense', 'aerospace-defense', [],
))
NEWS_AND_TRADING_SOURCES.append(spdr_holdings_source(
    'earth.spdr-xph-holdings', 'SPDR XPH Holdings', 'XPH', 'SPDR S&P Pharmaceuticals', 'pharma', [],
))
NEWS_AND_TRADING_SOURCES.append(spdr_holdings_source(
    'earth.spdr-xsw-holdings', 'SPDR XSW Holdings', 'XSW', 'SPDR S&P Software & Services', 'technology', [],
))
NEWS_AND_TRADING_SOURCES.append(spdr_holdings_source(
    'earth.spdr-xtn-holdings', 'SPDR XTN Holdings', 'XTN', 'SPDR S&P Transportation', 'transportation', [],
))
NEWS_AND_TRADING_SOURCES.append(spdr_holdings_source(
    'earth.spdr-xes-holdings', 'SPDR XES Holdings', 'XES', 'SPDR S&P Oil & Gas Equipment & Services', 'energy-services', [],
))
NEWS_AND_TRADING_SOURCES.append(spdr_holdings_source(
    'earth.spdr-xhe-holdings', 'SPDR XHE Holdings', 'XHE', 'SPDR S&P Health Care Equipment', 'healthcare', [],
))
NEWS_AND_TRADING_SOURCES.append(spdr_holdings_source(
    'earth.spdr-xhs-holdings', 'SPDR XHS Holdings', 'XHS', 'SPDR S&P Health Care Services', 'healthcare', [],
))
NEWS_AND_TRADING_SOURCES.append(spdr_holdings_source(
    'earth.spdr-kbe-holdings', 'SPDR KBE Holdings', 'KBE', 'SPDR S&P Bank', 'banks', [],
))
NEWS_AND_TRADING_SOURCES.append(spdr_holdings_source(
    'earth.spdr-kie-holdings', 'SPDR KIE Holdings', 'KIE', 'SPDR S&P Insurance', 'insurance', [],
))
NEWS_AND_TRADING_SOURCES.append(spdr_holdings_source(
    'earth.spdr-kce-holdings', 'SPDR KCE Holdings', 'KCE', 'SPDR S&P Capital Markets', 'capital-markets', [],
))
NEWS_AND_TRADING_SOURCES.append(spdr_holdings_source(
    'earth.spdr-xtl-holdings', 'SPDR XTL Holdings', 'XTL', 'SPDR S&P Telecom', 'telecom', [],
))
NEWS_AND_TRADING_SOURCES.append(spdr_holdings_source(
    'earth.spdr-xsd-holdings', 'SPDR XSD Holdings', 'XSD', 'SPDR S&P Semiconductor', 'semiconductors', [],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_filings_source(
    'earth.sec-crwv-filings', 'SEC CoreWeave Filings', 1769628, 'CRWV', 'CoreWeave',
    'New York financial center', 40.706, -74.011, 'ai-infrastructure',
    ['CoreWeave', 'AI-infrastructure', 'filings'], [],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_filings_source(
    'earth.sec-so-filings', 'SEC Southern Company Filings', 92122, 'SO', 'Southern Company',
    'Atlanta utility center', 33.749, -84.388, 'utilities',
    ['Southern-Company', 'utilities', 'power-demand', 'filings'], [],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_filings_source(
    'earth.sec-vst-filings', 'SEC Vistra Filings', 1692819, 'VST', 'Vistra',
    'Texas power center', 32.776, -96.797, 'utilities',
    ['Vistra', 'utilities', 'power-demand', 'filings'], [],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_filings_source(
    'earth.sec-ceg-filings', 'SEC Constellation Energy Filings', 1868275, 'CEG', 'Constellation Energy',
    'Baltimore utility center', 39.29, -76.612, 'utilities',
    ['Constellation-Energy', 'utilities', 'nuclear', 'power-demand', 'filings'], [],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-crwv-fundamentals', 'CoreWeave SEC Fundamentals',
    'CoreWeave SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow — the AI-infrastructure credit theme.', '0001769628', 'CRWV', 'CoreWeave',
    'New York financial center', 40.706, -74.011,
    ['CRWV', 'CoreWeave', 'AI-infrastructure', 'fundamentals'], [],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-so-fundamentals', 'Southern Company SEC Fundamentals',
    'Southern Company SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow — data-center power-demand beneficiary.', '0000092122', 'SO', 'Southern Company',
    'Atlanta utility center', 33.749, -84.388,
    ['SO', 'Southern-Company', 'utilities', 'power-demand', 'fundamentals'], [],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-vst-fundamentals', 'Vistra SEC Fundamentals',
    'Vistra SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow — data-center power-demand beneficiary.', '0001692819', 'VST', 'Vistra',
    'Texas power center', 32.776, -96.797,
    ['VST', 'Vistra', 'utilities', 'power-demand', 'fundamentals'], [],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-ceg-fundamentals', 'Constellation Energy SEC Fundamentals',
    'Constellation Energy SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow — nuclear power-demand beneficiary.', '0001868275', 'CEG', 'Constellation Energy',
    'Baltimore utility center', 39.29, -76.612,
    ['CEG', 'Constellation-Energy', 'nuclear', 'power-demand', 'fundamentals'], [],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-apple-fundamentals', 'Apple SEC Fundamentals',
    'Apple SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000320193', 'AAPL', 'Apple',
    'Apple Cupertino headquarters', 37.323, -122.032,
    ['AAPL', 'Apple', 'fundamentals', 'mega-cap-tech'], ['earth.keylevels-apple', 'earth.options-apple'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-microsoft-fundamentals', 'Microsoft SEC Fundamentals',
    'Microsoft SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000789019', 'MSFT', 'Microsoft',
    'Microsoft Redmond headquarters', 47.674, -122.121,
    ['MSFT', 'Microsoft', 'fundamentals', 'mega-cap-tech'], ['earth.keylevels-microsoft', 'earth.options-microsoft'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-nvidia-fundamentals', 'NVIDIA SEC Fundamentals',
    'NVIDIA SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0001045810', 'NVDA', 'NVIDIA',
    'NVIDIA Santa Clara headquarters', 37.37, -121.963,
    ['NVDA', 'NVIDIA', 'fundamentals', 'semiconductors'], ['earth.keylevels-nvidia', 'earth.options-nvidia'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-alphabet-fundamentals', 'Alphabet SEC Fundamentals',
    'Alphabet SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0001652044', 'GOOGL', 'Alphabet',
    'Alphabet Mountain View headquarters', 37.422, -122.084,
    ['GOOGL', 'Alphabet', 'fundamentals', 'mega-cap-tech'], ['earth.keylevels-alphabet', 'earth.options-alphabet'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-amazon-fundamentals', 'Amazon SEC Fundamentals',
    'Amazon SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0001018724', 'AMZN', 'Amazon',
    'Amazon Seattle headquarters', 47.606, -122.332,
    ['AMZN', 'Amazon', 'fundamentals', 'mega-cap-tech'], ['earth.keylevels-amazon', 'earth.options-amazon'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-tesla-fundamentals', 'Tesla SEC Fundamentals',
    'Tesla SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0001318605', 'TSLA', 'Tesla',
    'Tesla Austin headquarters', 30.267, -97.743,
    ['TSLA', 'Tesla', 'fundamentals', 'EV'], ['earth.keylevels-tesla', 'earth.options-tesla'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-jpmorgan-fundamentals', 'JPMorgan SEC Fundamentals',
    'JPMorgan SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000019617', 'JPM', 'JPMorgan Chase',
    'JPMorgan New York headquarters', 40.706, -74.011,
    ['JPM', 'JPMorgan', 'fundamentals', 'banks'], ['earth.keylevels-jpmorgan', 'earth.options-jpmorgan'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-exxon-fundamentals', 'Exxon Mobil SEC Fundamentals',
    'Exxon Mobil SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000034088', 'XOM', 'Exxon Mobil',
    'Exxon Mobil Irving headquarters', 32.814, -96.949,
    ['XOM', 'Exxon', 'fundamentals', 'energy'], ['earth.keylevels-exxon', 'earth.options-exxon'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-meta-fundamentals', 'Meta Platforms SEC Fundamentals',
    'Meta SEC XBRL fundamentals with revenue/income/assets/cash/debt/equity/cash-flow key levels, MSA, and ticker correlations.', '0001326801', 'META', 'Meta Platforms',
    'Meta Menlo Park headquarters', 37.485, -122.148,
    ['META', 'Meta', 'fundamentals', 'mega-cap-tech'], ['earth.keylevels-meta', 'earth.options-meta'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-berkshire-fundamentals', 'Berkshire Hathaway SEC Fundamentals',
    'Berkshire Hathaway SEC XBRL fundamentals with revenue/income/assets/cash/debt/equity/cash-flow key levels, MSA, and financial-sector correlations.', '0001067983', 'BRK-B', 'Berkshire Hathaway',
    'Berkshire Hathaway Omaha headquarters', 41.256, -95.934,
    ['BRK-B', 'Berkshire', 'fundamentals', 'financials'], ['earth.keylevels-financial-xlf', 'earth.options-financial-xlf'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-broadcom-fundamentals', 'Broadcom SEC Fundamentals',
    'Broadcom SEC XBRL fundamentals with revenue/income/assets/cash/debt/equity/cash-flow key levels, MSA, and ticker correlations.', '0001730168', 'AVGO', 'Broadcom',
    'Broadcom Palo Alto headquarters', 37.441, -122.143,
    ['AVGO', 'Broadcom', 'fundamentals', 'semiconductors'], ['earth.keylevels-broadcom', 'earth.options-broadcom'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-amd-fundamentals', 'AMD SEC Fundamentals',
    'AMD SEC XBRL fundamentals with revenue/income/assets/cash/debt/equity/cash-flow key levels, MSA, and ticker correlations.', '0000002488', 'AMD', 'Advanced Micro Devices',
    'AMD Santa Clara headquarters', 37.386, -121.963,
    ['AMD', 'semiconductors', 'fundamentals', 'AI'], ['earth.keylevels-amd', 'earth.options-amd'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-netflix-fundamentals', 'Netflix SEC Fundamentals',
    'Netflix SEC XBRL fundamentals with revenue/income/assets/cash/debt/equity/cash-flow key levels, MSA, and ticker correlations.', '0001065280', 'NFLX', 'Netflix',
    'Netflix Los Gatos headquarters', 37.235, -121.962,
    ['NFLX', 'Netflix', 'fundamentals', 'streaming'], ['earth.keylevels-netflix', 'earth.options-netflix'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-palantir-fundamentals', 'Palantir SEC Fundamentals',
    'Palantir SEC XBRL fundamentals with revenue/income/assets/cash/debt/equity/cash-flow key levels, MSA, and ticker correlations.', '0001321655', 'PLTR', 'Palantir Technologies',
    'Palantir Denver headquarters', 39.739, -104.99,
    ['PLTR', 'Palantir', 'fundamentals', 'AI'], ['earth.keylevels-palantir', 'earth.options-palantir'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-coinbase-fundamentals', 'Coinbase SEC Fundamentals',
    'Coinbase SEC XBRL fundamentals with revenue/income/assets/cash/debt/equity/cash-flow key levels, MSA, crypto-market correlations, and ticker positioning.', '0001679788', 'COIN', 'Coinbase Global',
    'Coinbase San Francisco center', 37.774, -122.419,
    ['COIN', 'Coinbase', 'fundamentals', 'crypto'], ['earth.keylevels-coinbase', 'earth.options-coinbase'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-strategy-fundamentals', 'Strategy SEC Fundamentals',
    'Strategy SEC XBRL fundamentals with revenue/income/assets/cash/debt/equity/cash-flow key levels, MSA, Bitcoin-treasury correlations, and ticker positioning.', '0001050446', 'MSTR', 'Strategy',
    'Strategy Tysons headquarters', 38.918, -77.231,
    ['MSTR', 'Strategy', 'fundamentals', 'Bitcoin-treasury'], ['earth.keylevels-microstrategy', 'earth.options-microstrategy'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-lilly-fundamentals', 'Eli Lilly SEC Fundamentals',
    'Eli Lilly SEC XBRL fundamentals with revenue/income/assets/cash/debt/equity/cash-flow key levels, MSA, and healthcare correlations.', '0000059478', 'LLY', 'Eli Lilly',
    'Eli Lilly Indianapolis headquarters', 39.768, -86.158,
    ['LLY', 'Eli-Lilly', 'fundamentals', 'healthcare'], ['earth.keylevels-etf-spy', 'earth.options-sp500-spy'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-walmart-fundamentals', 'Walmart SEC Fundamentals',
    'Walmart SEC XBRL fundamentals with revenue/income/assets/cash/debt/equity/cash-flow key levels, MSA, and consumer/retail correlations.', '0000104169', 'WMT', 'Walmart',
    'Walmart Bentonville headquarters', 36.372, -94.208,
    ['WMT', 'Walmart', 'fundamentals', 'consumer-retail'], ['earth.keylevels-etf-spy', 'earth.options-sp500-spy'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-cvx-fundamentals', 'Chevron SEC Fundamentals',
    'Chevron SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000093410', 'CVX', 'Chevron',
    'Chevron headquarters Houston', 29.760, -95.363,
    ['CVX', 'oil', 'energy', 'SEC', 'fundamentals'], ['earth.cftc-wti-crude-positioning', 'earth.keylevels-wti-crude', 'earth.sec-cvx-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-cost-fundamentals', 'Costco Wholesale SEC Fundamentals',
    'Costco Wholesale SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000909832', 'COST', 'Costco Wholesale',
    'Costco headquarters Issaquah', 47.530, -122.032,
    ['COST', 'retail', 'consumer', 'SEC', 'fundamentals'], ['earth.options-staples-xlp', 'earth.sec-cost-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-bac-fundamentals', 'Bank of America SEC Fundamentals',
    'Bank of America SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000070858', 'BAC', 'Bank of America',
    'Bank of America headquarters Charlotte', 35.227, -80.843,
    ['BAC', 'banks', 'credit', 'SEC', 'fundamentals'], ['earth.options-financial-xlf', 'earth.sec-bac-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-v-fundamentals', 'Visa SEC Fundamentals',
    'Visa SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0001403161', 'V', 'Visa',
    'Visa headquarters San Francisco', 37.774, -122.419,
    ['V', 'payments', 'consumer-credit', 'SEC', 'fundamentals'], ['earth.options-financial-xlf', 'earth.sec-v-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-ma-fundamentals', 'Mastercard SEC Fundamentals',
    'Mastercard SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0001141391', 'MA', 'Mastercard',
    'Mastercard headquarters Purchase', 41.044, -73.714,
    ['MA', 'payments', 'consumer-credit', 'SEC', 'fundamentals'], ['earth.options-financial-xlf', 'earth.sec-ma-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-unh-fundamentals', 'UnitedHealth Group SEC Fundamentals',
    'UnitedHealth Group SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000731766', 'UNH', 'UnitedHealth Group',
    'UnitedHealth headquarters Minnetonka', 44.921, -93.467,
    ['UNH', 'healthcare', 'insurance', 'SEC', 'fundamentals'], ['earth.options-healthcare-xlv', 'earth.sec-unh-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-hd-fundamentals', 'Home Depot SEC Fundamentals',
    'Home Depot SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000354950', 'HD', 'Home Depot',
    'Home Depot headquarters Atlanta', 33.749, -84.388,
    ['HD', 'retail', 'housing', 'SEC', 'fundamentals'], ['earth.options-sp500-spy', 'earth.sec-hd-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-pg-fundamentals', 'Procter & Gamble SEC Fundamentals',
    'Procter & Gamble SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000080424', 'PG', 'Procter & Gamble',
    'Procter and Gamble headquarters Cincinnati', 39.103, -84.512,
    ['PG', 'consumer-staples', 'SEC', 'fundamentals'], ['earth.options-staples-xlp', 'earth.sec-pg-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-ko-fundamentals', 'Coca-Cola SEC Fundamentals',
    'Coca-Cola SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000021344', 'KO', 'Coca-Cola',
    'Coca-Cola headquarters Atlanta', 33.749, -84.388,
    ['KO', 'consumer-staples', 'beverages', 'SEC', 'fundamentals'], ['earth.options-staples-xlp', 'earth.sec-ko-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-pfe-fundamentals', 'Pfizer SEC Fundamentals',
    'Pfizer SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000078003', 'PFE', 'Pfizer',
    'Pfizer headquarters New York', 40.754, -73.989,
    ['PFE', 'healthcare', 'pharma', 'SEC', 'fundamentals'], ['earth.options-healthcare-xlv', 'earth.sec-pfe-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-csco-fundamentals', 'Cisco Systems SEC Fundamentals',
    'Cisco Systems SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000858877', 'CSCO', 'Cisco Systems',
    'Cisco headquarters San Jose', 37.338, -121.890,
    ['CSCO', 'technology', 'networking', 'SEC', 'fundamentals'], ['earth.options-technology-xlk', 'earth.sec-csco-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-orcl-fundamentals', 'Oracle SEC Fundamentals',
    'Oracle SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0001341439', 'ORCL', 'Oracle',
    'Oracle headquarters Austin', 30.267, -97.743,
    ['ORCL', 'technology', 'cloud', 'SEC', 'fundamentals'], ['earth.options-technology-xlk', 'earth.sec-orcl-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-fcx-fundamentals', 'Freeport-McMoRan SEC Fundamentals',
    'Freeport-McMoRan SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000831259', 'FCX', 'Freeport-McMoRan',
    'Freeport headquarters Phoenix', 33.448, -112.074,
    ['FCX', 'copper', 'mining', 'SEC', 'fundamentals'], ['earth.cftc-copper-positioning', 'earth.keylevels-copper', 'earth.sec-fcx-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-nue-fundamentals', 'Nucor SEC Fundamentals',
    'Nucor SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000073309', 'NUE', 'Nucor',
    'Nucor headquarters Charlotte', 35.227, -80.843,
    ['NUE', 'steel', 'metals', 'SEC', 'fundamentals'], ['earth.cftc-copper-positioning', 'earth.google-news-metals-mining', 'earth.sec-nue-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-mu-fundamentals', 'Micron Technology SEC Fundamentals',
    'Micron Technology SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000723125', 'MU', 'Micron Technology',
    'Micron headquarters Boise', 43.615, -116.202,
    ['MU', 'memory', 'semiconductors', 'SEC', 'fundamentals'], ['earth.options-semiconductor-smh', 'earth.google-news-semiconductor-technology', 'earth.sec-mu-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-intc-fundamentals', 'Intel SEC Fundamentals',
    'Intel SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000050863', 'INTC', 'Intel',
    'Intel headquarters Santa Clara', 37.387, -121.963,
    ['INTC', 'semiconductors', 'AI', 'SEC', 'fundamentals'], ['earth.options-semiconductor-smh', 'earth.google-news-semiconductor-technology', 'earth.sec-intc-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-qcom-fundamentals', 'Qualcomm SEC Fundamentals',
    'Qualcomm SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000804328', 'QCOM', 'Qualcomm',
    'Qualcomm headquarters San Diego', 32.715, -117.161,
    ['QCOM', 'semiconductors', 'wireless', 'SEC', 'fundamentals'], ['earth.options-semiconductor-smh', 'earth.google-news-semiconductor-technology', 'earth.sec-qcom-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-txn-fundamentals', 'Texas Instruments SEC Fundamentals',
    'Texas Instruments SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000097476', 'TXN', 'Texas Instruments',
    'Texas Instruments headquarters Dallas', 32.776, -96.797,
    ['TXN', 'semiconductors', 'industrial', 'SEC', 'fundamentals'], ['earth.options-semiconductor-smh', 'earth.google-news-semiconductor-technology', 'earth.sec-txn-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-amat-fundamentals', 'Applied Materials SEC Fundamentals',
    'Applied Materials SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000006951', 'AMAT', 'Applied Materials',
    'Applied Materials headquarters Santa Clara', 37.389, -121.963,
    ['AMAT', 'semiconductor-equipment', 'AI', 'SEC', 'fundamentals'], ['earth.options-semiconductor-smh', 'earth.google-news-semiconductor-technology', 'earth.sec-amat-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-uber-fundamentals', 'Uber Technologies SEC Fundamentals',
    'Uber Technologies SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0001543151', 'UBER', 'Uber Technologies',
    'Uber headquarters San Francisco', 37.774, -122.419,
    ['UBER', 'mobility', 'delivery', 'fuel-costs', 'SEC', 'fundamentals'], ['earth.freightwaves-logistics-news', 'earth.keylevels-wti-crude', 'earth.sec-uber-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-abnb-fundamentals', 'Airbnb SEC Fundamentals',
    'Airbnb SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0001559720', 'ABNB', 'Airbnb',
    'Airbnb headquarters San Francisco', 37.774, -122.419,
    ['ABNB', 'travel', 'consumer', 'SEC', 'fundamentals'], ['earth.options-sp500-spy', 'earth.sec-abnb-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-crwd-fundamentals', 'CrowdStrike SEC Fundamentals',
    'CrowdStrike SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0001535527', 'CRWD', 'CrowdStrike',
    'CrowdStrike headquarters Austin', 30.267, -97.743,
    ['CRWD', 'cybersecurity', 'technology', 'SEC', 'fundamentals'], ['earth.google-news-cyber-infrastructure', 'earth.options-technology-xlk', 'earth.sec-crwd-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-snow-fundamentals', 'Snowflake SEC Fundamentals',
    'Snowflake SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0001640147', 'SNOW', 'Snowflake',
    'Snowflake headquarters Bozeman', 45.679, -111.037,
    ['SNOW', 'cloud', 'data', 'SEC', 'fundamentals'], ['earth.options-technology-xlk', 'earth.sec-snow-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-ddog-fundamentals', 'Datadog SEC Fundamentals',
    'Datadog SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0001561550', 'DDOG', 'Datadog',
    'Datadog headquarters New York', 40.706, -74.011,
    ['DDOG', 'cloud', 'observability', 'SEC', 'fundamentals'], ['earth.options-technology-xlk', 'earth.sec-ddog-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-net-fundamentals', 'Cloudflare SEC Fundamentals',
    'Cloudflare SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0001477333', 'NET', 'Cloudflare',
    'Cloudflare headquarters San Francisco', 37.774, -122.419,
    ['NET', 'cybersecurity', 'internet-infrastructure', 'SEC', 'fundamentals'], ['earth.google-news-cyber-infrastructure', 'earth.options-technology-xlk', 'earth.sec-net-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-panw-fundamentals', 'Palo Alto Networks SEC Fundamentals',
    'Palo Alto Networks SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0001327567', 'PANW', 'Palo Alto Networks',
    'Palo Alto Networks headquarters Santa Clara', 37.389, -121.963,
    ['PANW', 'cybersecurity', 'technology', 'SEC', 'fundamentals'], ['earth.google-news-cyber-infrastructure', 'earth.options-technology-xlk', 'earth.sec-panw-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-sofi-fundamentals', 'SoFi Technologies SEC Fundamentals',
    'SoFi Technologies SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0001818874', 'SOFI', 'SoFi Technologies',
    'SoFi headquarters San Francisco', 37.774, -122.419,
    ['SOFI', 'fintech', 'consumer-credit', 'SEC', 'fundamentals'], ['earth.options-financial-xlf', 'earth.fred-bamlh0a0hym2', 'earth.sec-sofi-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-hood-fundamentals', 'Robinhood Markets SEC Fundamentals',
    'Robinhood Markets SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0001783879', 'HOOD', 'Robinhood Markets',
    'Robinhood headquarters Menlo Park', 37.453, -122.181,
    ['HOOD', 'brokerage', 'retail-trading', 'crypto', 'SEC', 'fundamentals'], ['earth.options-coinbase', 'earth.keylevels-bitcoin', 'earth.sec-hood-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-rivn-fundamentals', 'Rivian Automotive SEC Fundamentals',
    'Rivian Automotive SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0001874178', 'RIVN', 'Rivian Automotive',
    'Rivian headquarters Irvine', 33.684, -117.826,
    ['RIVN', 'electric-vehicles', 'consumer', 'SEC', 'fundamentals'], ['earth.options-tesla', 'earth.google-news-energy-commodities', 'earth.sec-rivn-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-f-fundamentals', 'Ford Motor SEC Fundamentals',
    'Ford Motor SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000037996', 'F', 'Ford Motor',
    'Ford headquarters Dearborn', 42.322, -83.176,
    ['Ford', 'autos', 'consumer', 'SEC', 'fundamentals'], ['earth.options-sp500-spy', 'earth.google-news-world-markets', 'earth.sec-f-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-gm-fundamentals', 'General Motors SEC Fundamentals',
    'General Motors SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0001467858', 'GM', 'General Motors',
    'General Motors headquarters Detroit', 42.331, -83.045,
    ['GM', 'autos', 'consumer', 'SEC', 'fundamentals'], ['earth.options-sp500-spy', 'earth.google-news-world-markets', 'earth.sec-gm-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-slb-fundamentals', 'SLB SEC Fundamentals',
    'SLB SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000087347', 'SLB', 'SLB',
    'SLB headquarters Houston', 29.760, -95.363,
    ['SLB', 'oil-services', 'energy', 'SEC', 'fundamentals'], ['earth.options-oil-services-oih', 'earth.keylevels-wti-crude', 'earth.sec-slb-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-cop-fundamentals', 'ConocoPhillips SEC Fundamentals',
    'ConocoPhillips SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0001163165', 'COP', 'ConocoPhillips',
    'ConocoPhillips headquarters Houston', 29.760, -95.363,
    ['COP', 'oil', 'natural-gas', 'SEC', 'fundamentals'], ['earth.options-oil-exploration-xop', 'earth.keylevels-wti-crude', 'earth.sec-cop-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-oxy-fundamentals', 'Occidental Petroleum SEC Fundamentals',
    'Occidental Petroleum SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000797468', 'OXY', 'Occidental Petroleum',
    'Occidental headquarters Houston', 29.760, -95.363,
    ['OXY', 'oil', 'energy', 'SEC', 'fundamentals'], ['earth.options-oil-exploration-xop', 'earth.keylevels-wti-crude', 'earth.sec-oxy-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-cat-fundamentals', 'Caterpillar SEC Fundamentals',
    'Caterpillar SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000018230', 'CAT', 'Caterpillar',
    'Caterpillar headquarters Irving', 32.814, -96.949,
    ['CAT', 'industrials', 'infrastructure', 'commodities', 'SEC', 'fundamentals'], ['earth.google-news-world-markets', 'earth.google-news-metals-mining', 'earth.sec-cat-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-de-fundamentals', 'Deere & SEC Fundamentals',
    'Deere & SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000315189', 'DE', 'Deere &',
    'Deere headquarters Moline', 41.506, -90.515,
    ['DE', 'agriculture', 'machinery', 'SEC', 'fundamentals'], ['earth.cftc-corn-positioning', 'earth.cftc-soybeans-positioning', 'earth.sec-de-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-ba-fundamentals', 'Boeing SEC Fundamentals',
    'Boeing SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000012927', 'BA', 'Boeing',
    'Boeing headquarters Arlington', 38.881, -77.104,
    ['BA', 'aerospace', 'aviation', 'defense', 'SEC', 'fundamentals'], ['earth.google-news-aviation-transport', 'earth.adsb-military-aircraft', 'earth.sec-ba-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-ge-fundamentals', 'GE Aerospace SEC Fundamentals',
    'GE Aerospace SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000040545', 'GE', 'GE Aerospace',
    'GE Aerospace headquarters Cincinnati', 39.103, -84.512,
    ['GE', 'aerospace', 'industrials', 'SEC', 'fundamentals'], ['earth.google-news-aviation-transport', 'earth.options-sp500-spy', 'earth.sec-ge-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-lmt-fundamentals', 'Lockheed Martin SEC Fundamentals',
    'Lockheed Martin SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000936468', 'LMT', 'Lockheed Martin',
    'Lockheed Martin headquarters Bethesda', 38.984, -77.094,
    ['LMT', 'defense', 'aerospace', 'geopolitics', 'SEC', 'fundamentals'], ['earth.gdelt-global-news-events', 'earth.adsb-military-aircraft', 'earth.sec-lmt-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-rtx-fundamentals', 'RTX SEC Fundamentals',
    'RTX SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000101829', 'RTX', 'RTX',
    'RTX headquarters Arlington', 38.881, -77.104,
    ['RTX', 'defense', 'aerospace', 'geopolitics', 'SEC', 'fundamentals'], ['earth.gdelt-global-news-events', 'earth.adsb-military-aircraft', 'earth.sec-rtx-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-ups-fundamentals', 'United Parcel Service SEC Fundamentals',
    'United Parcel Service SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0001090727', 'UPS', 'United Parcel Service',
    'UPS headquarters Atlanta', 33.749, -84.388,
    ['UPS', 'logistics', 'freight', 'e-commerce', 'SEC', 'fundamentals'], ['earth.freightwaves-logistics-news', 'earth.adsb-louisville-cargo-traffic', 'earth.sec-ups-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-fdx-fundamentals', 'FedEx SEC Fundamentals',
    'FedEx SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0001048911', 'FDX', 'FedEx',
    'FedEx headquarters Memphis', 35.149, -90.049,
    ['FDX', 'logistics', 'freight', 'aviation', 'SEC', 'fundamentals'], ['earth.freightwaves-logistics-news', 'earth.adsb-memphis-cargo-traffic', 'earth.sec-fdx-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-abbvie-fundamentals', 'AbbVie SEC Fundamentals',
    'AbbVie SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0001551152', 'ABBV', 'AbbVie',
    'North Chicago pharmaceutical center', 42.325, -87.841,
    ['ABBV', 'healthcare', 'pharmaceuticals', 'SEC', 'fundamentals'], ['earth.options-abbvie', 'earth.keylevels-abbvie', 'earth.sec-abbvie-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-merck-fundamentals', 'Merck &, SEC Fundamentals',
    'Merck &, SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000310158', 'MRK', 'Merck &,',
    'Rahway pharmaceutical center', 40.608, -74.277,
    ['MRK', 'healthcare', 'pharmaceuticals', 'SEC', 'fundamentals'], ['earth.options-merck', 'earth.keylevels-merck', 'earth.sec-merck-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-adobe-fundamentals', 'Adobe SEC Fundamentals',
    'Adobe SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000796343', 'ADBE', 'Adobe',
    'San Jose technology center', 37.338, -121.895,
    ['ADBE', 'software', 'AI', 'SEC', 'fundamentals'], ['earth.options-adobe', 'earth.keylevels-adobe', 'earth.sec-adobe-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-salesforce-fundamentals', 'Salesforce, SEC Fundamentals',
    'Salesforce, SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0001108524', 'CRM', 'Salesforce,',
    'San Francisco technology center', 37.774, -122.419,
    ['CRM', 'software', 'cloud', 'SEC', 'fundamentals'], ['earth.options-salesforce', 'earth.keylevels-salesforce', 'earth.sec-salesforce-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-mcdonalds-fundamentals', 'McDonalds SEC Fundamentals',
    'McDonalds SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000063908', 'MCD', 'McDonalds',
    'Chicago restaurant center', 41.878, -87.632,
    ['MCD', 'restaurants', 'consumer', 'SEC', 'fundamentals'], ['earth.options-mcdonalds', 'earth.keylevels-mcdonalds', 'earth.sec-mcdonalds-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-wells-fargo-fundamentals', 'Wells Fargo & Company SEC Fundamentals',
    'Wells Fargo & Company SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000072971', 'WFC', 'Wells Fargo & Company',
    'San Francisco banking center', 37.774, -122.419,
    ['WFC', 'banks', 'credit', 'SEC', 'fundamentals'], ['earth.options-wells-fargo', 'earth.keylevels-wells-fargo', 'earth.sec-wells-fargo-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-thermo-fisher-fundamentals', 'Thermo Fisher Scientific SEC Fundamentals',
    'Thermo Fisher Scientific SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000097745', 'TMO', 'Thermo Fisher Scientific',
    'Waltham life-sciences center', 42.376, -71.248,
    ['TMO', 'life-sciences', 'healthcare', 'SEC', 'fundamentals'], ['earth.options-thermo-fisher', 'earth.keylevels-thermo-fisher', 'earth.sec-thermo-fisher-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-accenture-fundamentals', 'Accenture SEC Fundamentals',
    'Accenture SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0001467373', 'ACN', 'Accenture',
    'Dublin professional-services center', 53.349, -6.260,
    ['ACN', 'consulting', 'enterprise-services', 'SEC', 'fundamentals'], ['earth.options-accenture', 'earth.keylevels-accenture', 'earth.sec-accenture-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-danaher-fundamentals', 'Danaher SEC Fundamentals',
    'Danaher SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000313616', 'DHR', 'Danaher',
    'Washington life-sciences center', 38.907, -77.036,
    ['DHR', 'life-sciences', 'healthcare', 'SEC', 'fundamentals'], ['earth.options-danaher', 'earth.keylevels-danaher', 'earth.sec-danaher-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-linde-fundamentals', 'Linde SEC Fundamentals',
    'Linde SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0001707925', 'LIN', 'Linde',
    'Guildford industrial-gases center', 51.236, -0.570,
    ['LIN', 'industrial-gases', 'materials', 'SEC', 'fundamentals'], ['earth.options-linde', 'earth.keylevels-linde', 'earth.sec-linde-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-nextera-fundamentals', 'NextEra Energy SEC Fundamentals',
    'NextEra Energy SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000753308', 'NEE', 'NextEra Energy',
    'Juno Beach utility center', 26.889, -80.057,
    ['NEE', 'utilities', 'renewable-energy', 'SEC', 'fundamentals'], ['earth.options-nextera', 'earth.keylevels-nextera', 'earth.sec-nextera-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-philip-morris-fundamentals', 'Philip Morris International SEC Fundamentals',
    'Philip Morris International SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0001413329', 'PM', 'Philip Morris International',
    'New York consumer center', 40.706, -74.011,
    ['PM', 'consumer-staples', 'tobacco', 'SEC', 'fundamentals'], ['earth.options-philip-morris', 'earth.keylevels-philip-morris', 'earth.sec-philip-morris-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-honeywell-fundamentals', 'Honeywell International SEC Fundamentals',
    'Honeywell International SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000773840', 'HON', 'Honeywell International',
    'Charlotte industrial center', 35.227, -80.843,
    ['HON', 'industrials', 'automation', 'SEC', 'fundamentals'], ['earth.options-honeywell', 'earth.keylevels-honeywell', 'earth.sec-honeywell-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-lowes-fundamentals', 'Lowes Companies SEC Fundamentals',
    'Lowes Companies SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000060667', 'LOW', 'Lowes Companies',
    'Mooresville retail center', 35.584, -80.810,
    ['LOW', 'retail', 'housing', 'SEC', 'fundamentals'], ['earth.options-lowes', 'earth.keylevels-lowes', 'earth.sec-lowes-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-ibm-fundamentals', 'International Business Machines SEC Fundamentals',
    'International Business Machines SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000051143', 'IBM', 'International Business Machines',
    'Armonk technology center', 41.126, -73.714,
    ['IBM', 'enterprise-software', 'AI', 'SEC', 'fundamentals'], ['earth.options-ibm', 'earth.keylevels-ibm', 'earth.sec-ibm-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-amgen-fundamentals', 'Amgen SEC Fundamentals',
    'Amgen SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000318154', 'AMGN', 'Amgen',
    'Thousand Oaks biotech center', 34.170, -118.837,
    ['AMGN', 'biotech', 'pharmaceuticals', 'SEC', 'fundamentals'], ['earth.options-amgen', 'earth.keylevels-amgen', 'earth.sec-amgen-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-starbucks-fundamentals', 'Starbucks SEC Fundamentals',
    'Starbucks SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000829224', 'SBUX', 'Starbucks',
    'Seattle restaurant center', 47.606, -122.332,
    ['SBUX', 'restaurants', 'consumer', 'SEC', 'fundamentals'], ['earth.options-starbucks', 'earth.keylevels-starbucks', 'earth.sec-starbucks-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-booking-fundamentals', 'Booking SEC Fundamentals',
    'Booking SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0001075531', 'BKNG', 'Booking',
    'Norwalk travel center', 41.117, -73.408,
    ['BKNG', 'travel', 'consumer', 'SEC', 'fundamentals'], ['earth.options-booking', 'earth.keylevels-booking', 'earth.sec-booking-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-intuitive-surgical-fundamentals', 'Intuitive Surgical SEC Fundamentals',
    'Intuitive Surgical SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0001035267', 'ISRG', 'Intuitive Surgical',
    'Sunnyvale medical-device center', 37.368, -122.036,
    ['ISRG', 'medical-devices', 'healthcare', 'SEC', 'fundamentals'], ['earth.options-intuitive-surgical', 'earth.keylevels-intuitive-surgical', 'earth.sec-intuitive-surgical-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-servicenow-fundamentals', 'ServiceNow, SEC Fundamentals',
    'ServiceNow, SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0001373715', 'NOW', 'ServiceNow,',
    'Santa Clara software center', 37.354, -121.955,
    ['NOW', 'software', 'cloud', 'SEC', 'fundamentals'], ['earth.options-servicenow', 'earth.keylevels-servicenow', 'earth.sec-servicenow-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-intuit-fundamentals', 'Intuit SEC Fundamentals',
    'Intuit SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000896878', 'INTU', 'Intuit',
    'Mountain View software center', 37.422, -122.084,
    ['INTU', 'software', 'fintech', 'SEC', 'fundamentals'], ['earth.options-intuit', 'earth.keylevels-intuit', 'earth.sec-intuit-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-att-fundamentals', 'AT&T SEC Fundamentals',
    'AT&T SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000732717', 'T', 'AT&T',
    'Dallas telecom center', 32.776, -96.797,
    ['T', 'telecom', 'communications', 'SEC', 'fundamentals'], ['earth.options-att', 'earth.keylevels-att', 'earth.sec-att-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-verizon-fundamentals', 'Verizon Communications SEC Fundamentals',
    'Verizon Communications SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000732712', 'VZ', 'Verizon Communications',
    'New York telecom center', 40.706, -74.011,
    ['VZ', 'telecom', 'communications', 'SEC', 'fundamentals'], ['earth.options-verizon', 'earth.keylevels-verizon', 'earth.sec-verizon-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-comcast-fundamentals', 'Comcast SEC Fundamentals',
    'Comcast SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0001166691', 'CMCSA', 'Comcast',
    'Philadelphia media center', 39.952, -75.165,
    ['CMCSA', 'media', 'broadband', 'SEC', 'fundamentals'], ['earth.options-comcast', 'earth.keylevels-comcast', 'earth.sec-comcast-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-nike-fundamentals', 'Nike, SEC Fundamentals',
    'Nike, SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000320187', 'NKE', 'Nike,',
    'Beaverton consumer center', 45.487, -122.803,
    ['NKE', 'consumer', 'apparel', 'SEC', 'fundamentals'], ['earth.options-nike', 'earth.keylevels-nike', 'earth.sec-nike-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-disney-fundamentals', 'Walt Disney SEC Fundamentals',
    'Walt Disney SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0001744489', 'DIS', 'Walt Disney',
    'Burbank media center', 34.180, -118.309,
    ['DIS', 'media', 'entertainment', 'SEC', 'fundamentals'], ['earth.options-disney', 'earth.keylevels-disney', 'earth.sec-disney-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-alibaba-fundamentals', 'Alibaba Group Holding SEC Fundamentals',
    'Alibaba Group Holding SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0001577552', 'BABA', 'Alibaba Group Holding',
    'Hangzhou ecommerce center', 30.274, 120.155,
    ['BABA', 'ecommerce', 'China', 'cloud', 'SEC', 'fundamentals'], ['earth.options-alibaba', 'earth.keylevels-alibaba', 'earth.sec-alibaba-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-asml-fundamentals', 'ASML Holding SEC Fundamentals',
    'ASML Holding SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000937966', 'ASML', 'ASML Holding',
    'Veldhoven semiconductor-equipment center', 51.415, 5.409,
    ['ASML', 'semiconductors', 'lithography', 'equipment', 'SEC', 'fundamentals'], ['earth.options-asml', 'earth.keylevels-asml', 'earth.sec-asml-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-toyota-fundamentals', 'Toyota Motor SEC Fundamentals',
    'Toyota Motor SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0001094517', 'TM', 'Toyota Motor',
    'Toyota City automotive center', 35.082, 137.156,
    ['TM', 'automobiles', 'manufacturing', 'SEC', 'fundamentals'], ['earth.options-toyota', 'earth.keylevels-toyota', 'earth.sec-toyota-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-arm-holdings-fundamentals', 'Arm SEC Fundamentals',
    'Arm SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0001973239', 'ARM', 'Arm',
    'Cambridge semiconductor center', 52.205, 0.119,
    ['ARM', 'semiconductors', 'CPU', 'AI', 'SEC', 'fundamentals'], ['earth.options-arm-holdings', 'earth.keylevels-arm-holdings', 'earth.sec-arm-holdings-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-zscaler-fundamentals', 'Zscaler, SEC Fundamentals',
    'Zscaler, SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0001713683', 'ZS', 'Zscaler,',
    'San Jose cybersecurity center', 37.338, -121.895,
    ['ZS', 'cybersecurity', 'cloud', 'SEC', 'fundamentals'], ['earth.options-zscaler', 'earth.keylevels-zscaler', 'earth.sec-zscaler-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-mongodb-fundamentals', 'MongoDB, SEC Fundamentals',
    'MongoDB, SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0001441816', 'MDB', 'MongoDB,',
    'New York software center', 40.706, -74.011,
    ['MDB', 'software', 'databases', 'SEC', 'fundamentals'], ['earth.options-mongodb', 'earth.keylevels-mongodb', 'earth.sec-mongodb-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-shopify-fundamentals', 'Shopify SEC Fundamentals',
    'Shopify SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0001594805', 'SHOP', 'Shopify',
    'Ottawa ecommerce center', 45.421, -75.697,
    ['SHOP', 'ecommerce', 'software', 'SEC', 'fundamentals'], ['earth.options-shopify', 'earth.keylevels-shopify', 'earth.sec-shopify-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-paypal-fundamentals', 'PayPal, SEC Fundamentals',
    'PayPal, SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0001633917', 'PYPL', 'PayPal,',
    'San Jose payments center', 37.338, -121.895,
    ['PYPL', 'payments', 'fintech', 'SEC', 'fundamentals'], ['earth.options-paypal', 'earth.keylevels-paypal', 'earth.sec-paypal-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-blackstone-fundamentals', 'Blackstone SEC Fundamentals',
    'Blackstone SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0001393818', 'BX', 'Blackstone',
    'New York asset-management center', 40.706, -74.011,
    ['BX', 'asset-management', 'private-equity', 'SEC', 'fundamentals'], ['earth.options-blackstone', 'earth.keylevels-blackstone', 'earth.sec-blackstone-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-blackrock-fundamentals', 'BlackRock, SEC Fundamentals',
    'BlackRock, SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0002012383', 'BLK', 'BlackRock,',
    'New York asset-management center', 40.706, -74.011,
    ['BLK', 'asset-management', 'ETFs', 'SEC', 'fundamentals'], ['earth.options-blackrock', 'earth.keylevels-blackrock', 'earth.sec-blackrock-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-goldman-sachs-fundamentals', 'Goldman Sachs Group SEC Fundamentals',
    'Goldman Sachs Group SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000886982', 'GS', 'Goldman Sachs Group',
    'New York banking center', 40.706, -74.011,
    ['GS', 'banks', 'capital-markets', 'SEC', 'fundamentals'], ['earth.options-goldman-sachs', 'earth.keylevels-goldman-sachs', 'earth.sec-goldman-sachs-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-morgan-stanley-fundamentals', 'Morgan Stanley SEC Fundamentals',
    'Morgan Stanley SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000895421', 'MS', 'Morgan Stanley',
    'New York banking center', 40.706, -74.011,
    ['MS', 'banks', 'capital-markets', 'SEC', 'fundamentals'], ['earth.options-morgan-stanley', 'earth.keylevels-morgan-stanley', 'earth.sec-morgan-stanley-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-citigroup-fundamentals', 'Citigroup SEC Fundamentals',
    'Citigroup SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000831001', 'C', 'Citigroup',
    'New York banking center', 40.706, -74.011,
    ['C', 'banks', 'credit', 'SEC', 'fundamentals'], ['earth.options-citigroup', 'earth.keylevels-citigroup', 'earth.sec-citigroup-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-charles-schwab-fundamentals', 'Charles Schwab SEC Fundamentals',
    'Charles Schwab SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000316709', 'SCHW', 'Charles Schwab',
    'Westlake brokerage center', 32.991, -97.193,
    ['SCHW', 'brokerage', 'asset-management', 'SEC', 'fundamentals'], ['earth.options-charles-schwab', 'earth.keylevels-charles-schwab', 'earth.sec-charles-schwab-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-progressive-fundamentals', 'Progressive SEC Fundamentals',
    'Progressive SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000080661', 'PGR', 'Progressive',
    'Mayfield Village insurance center', 41.548, -81.443,
    ['PGR', 'insurance', 'financials', 'SEC', 'fundamentals'], ['earth.options-progressive', 'earth.keylevels-progressive', 'earth.sec-progressive-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-chubb-fundamentals', 'Chubb SEC Fundamentals',
    'Chubb SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000896159', 'CB', 'Chubb',
    'Zurich insurance center', 47.376, 8.541,
    ['CB', 'insurance', 'financials', 'SEC', 'fundamentals'], ['earth.options-chubb', 'earth.keylevels-chubb', 'earth.sec-chubb-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-travelers-fundamentals', 'Travelers Companies, SEC Fundamentals',
    'Travelers Companies, SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000086312', 'TRV', 'Travelers Companies,',
    'New York insurance center', 40.706, -74.011,
    ['TRV', 'insurance', 'financials', 'SEC', 'fundamentals'], ['earth.options-travelers', 'earth.keylevels-travelers', 'earth.sec-travelers-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-american-express-fundamentals', 'American Express SEC Fundamentals',
    'American Express SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000004962', 'AXP', 'American Express',
    'New York payments center', 40.706, -74.011,
    ['AXP', 'payments', 'consumer-credit', 'SEC', 'fundamentals'], ['earth.options-american-express', 'earth.keylevels-american-express', 'earth.sec-american-express-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-sp-global-fundamentals', 'S&P Global SEC Fundamentals',
    'S&P Global SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000064040', 'SPGI', 'S&P Global',
    'New York financial-data center', 40.706, -74.011,
    ['SPGI', 'financial-data', 'credit-ratings', 'SEC', 'fundamentals'], ['earth.options-sp-global', 'earth.keylevels-sp-global', 'earth.sec-sp-global-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-johnson-johnson-fundamentals', 'Johnson & Johnson SEC Fundamentals',
    'Johnson & Johnson SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000200406', 'JNJ', 'Johnson & Johnson',
    'New Brunswick healthcare center', 40.487, -74.444,
    ['JNJ', 'healthcare', 'pharmaceuticals', 'SEC', 'fundamentals'], ['earth.options-johnson-johnson', 'earth.keylevels-johnson-johnson', 'earth.sec-johnson-johnson-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-pepsico-fundamentals', 'PepsiCo SEC Fundamentals',
    'PepsiCo SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000077476', 'PEP', 'PepsiCo',
    'Purchase consumer center', 41.040, -73.715,
    ['PEP', 'consumer-staples', 'beverages', 'SEC', 'fundamentals'], ['earth.options-pepsico', 'earth.keylevels-pepsico', 'earth.sec-pepsico-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-tsmc-fundamentals', 'TSMC SEC Fundamentals',
    'TSMC SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0001046179', 'TSM', 'TSMC',
    'Hsinchu semiconductor center', 24.803, 120.965,
    ['TSM', 'semiconductors', 'foundry', 'Taiwan', 'SEC', 'fundamentals'], ['earth.options-tsmc', 'earth.keylevels-tsmc', 'earth.sec-tsmc-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-novo-nordisk-fundamentals', 'Novo Nordisk SEC Fundamentals',
    'Novo Nordisk SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0000353278', 'NVO', 'Novo Nordisk',
    'Bagsvaerd pharmaceutical center', 55.762, 12.455,
    ['NVO', 'pharmaceuticals', 'GLP-1', 'healthcare', 'SEC', 'fundamentals'], ['earth.options-novo-nordisk', 'earth.keylevels-novo-nordisk', 'earth.sec-novo-nordisk-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-sap-fundamentals', 'SAP SEC Fundamentals',
    'SAP SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.', '0001000184', 'SAP', 'SAP',
    'Walldorf software center', 49.306, 8.642,
    ['SAP', 'software', 'enterprise-software', 'SEC', 'fundamentals'], ['earth.options-sap', 'earth.keylevels-sap', 'earth.sec-sap-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-mara-fundamentals', "MARA Holdings SEC Fundamentals",
    "MARA Holdings SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.", "0001507605", "MARA", "MARA Holdings",
    "Fort Lauderdale bitcoin-mining center", 26.122, -80.137,
    ["MARA", "MARA Holdings", "Bitcoin", "crypto-mining", "SEC", "fundamentals"], ['earth.options-mara', 'earth.keylevels-mara', 'earth.sec-mara-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-riot-platforms-fundamentals', "Riot Platforms SEC Fundamentals",
    "Riot Platforms SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.", "0001167419", "RIOT", "Riot Platforms",
    "Castle Rock bitcoin-mining center", 39.372, -104.856,
    ["RIOT", "Riot Platforms", "Bitcoin", "crypto-mining", "SEC", "fundamentals"], ['earth.options-riot-platforms', 'earth.keylevels-riot-platforms', 'earth.sec-riot-platforms-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-hut-8-fundamentals', "Hut 8 SEC Fundamentals",
    "Hut 8 SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.", "0001964789", "HUT", "Hut 8",
    "Miami bitcoin-mining center", 25.761, -80.191,
    ["HUT", "Hut 8", "Bitcoin", "crypto-mining", "SEC", "fundamentals"], ['earth.options-hut-8', 'earth.keylevels-hut-8', 'earth.sec-hut-8-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-terawulf-fundamentals', "TeraWulf SEC Fundamentals",
    "TeraWulf SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.", "0001083301", "WULF", "TeraWulf",
    "Easton Maryland corporate center", 38.774, -76.076,
    ["WULF", "TeraWulf", "Bitcoin", "crypto-mining", "SEC", "fundamentals"], ['earth.options-terawulf', 'earth.keylevels-terawulf', 'earth.sec-terawulf-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-core-scientific-fundamentals', "Core Scientific SEC Fundamentals",
    "Core Scientific SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.", "0001839341", "CORZ", "Core Scientific",
    "Austin bitcoin-mining center", 30.267, -97.743,
    ["CORZ", "Core Scientific", "Bitcoin", "crypto-mining", "SEC", "fundamentals"], ['earth.options-core-scientific', 'earth.keylevels-core-scientific', 'earth.sec-core-scientific-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-roblox-fundamentals', "Roblox SEC Fundamentals",
    "Roblox SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.", "0001315098", "RBLX", "Roblox",
    "San Mateo gaming center", 37.562, -122.325,
    ["RBLX", "Roblox", "gaming", "consumer", "SEC", "fundamentals"], ['earth.options-roblox', 'earth.keylevels-roblox', 'earth.sec-roblox-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-draftkings-fundamentals', "DraftKings SEC Fundamentals",
    "DraftKings SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.", "0001883685", "DKNG", "DraftKings",
    "Boston sports-betting center", 42.36, -71.058,
    ["DKNG", "DraftKings", "sports-betting", "gaming", "SEC", "fundamentals"], ['earth.options-draftkings', 'earth.keylevels-draftkings', 'earth.sec-draftkings-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-gamestop-fundamentals', "GameStop SEC Fundamentals",
    "GameStop SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.", "0001326380", "GME", "GameStop",
    "Grapevine retail center", 32.934, -97.078,
    ["GME", "GameStop", "retail", "meme-stocks", "SEC", "fundamentals"], ['earth.options-gamestop', 'earth.keylevels-gamestop', 'earth.sec-gamestop-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-amc-entertainment-fundamentals', "AMC Entertainment SEC Fundamentals",
    "AMC Entertainment SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.", "0001411579", "AMC", "AMC Entertainment",
    "Leawood cinema center", 38.922, -94.616,
    ["AMC", "AMC Entertainment", "entertainment", "meme-stocks", "SEC", "fundamentals"], ['earth.options-amc-entertainment', 'earth.keylevels-amc-entertainment', 'earth.sec-amc-entertainment-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-carvana-fundamentals', "Carvana SEC Fundamentals",
    "Carvana SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.", "0001690820", "CVNA", "Carvana",
    "Tempe ecommerce-auto center", 33.414, -111.943,
    ["CVNA", "Carvana", "used-cars", "consumer-credit", "SEC", "fundamentals"], ['earth.options-carvana', 'earth.keylevels-carvana', 'earth.sec-carvana-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-affirm-fundamentals', "Affirm SEC Fundamentals",
    "Affirm SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.", "0001820953", "AFRM", "Affirm",
    "San Francisco consumer-credit center", 37.774, -122.419,
    ["AFRM", "Affirm", "fintech", "consumer-credit", "SEC", "fundamentals"], ['earth.options-affirm', 'earth.keylevels-affirm', 'earth.sec-affirm-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-upstart-fundamentals', "Upstart SEC Fundamentals",
    "Upstart SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.", "0001647639", "UPST", "Upstart",
    "San Mateo consumer-credit center", 37.562, -122.325,
    ["UPST", "Upstart", "fintech", "consumer-credit", "SEC", "fundamentals"], ['earth.options-upstart', 'earth.keylevels-upstart', 'earth.sec-upstart-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-c3ai-fundamentals', "C3.ai SEC Fundamentals",
    "C3.ai SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.", "0001577526", "AI", "C3.ai",
    "Redwood City enterprise-AI center", 37.485, -122.236,
    ["AI", "C3.ai", "artificial-intelligence", "software", "SEC", "fundamentals"], ['earth.options-c3ai', 'earth.keylevels-c3ai', 'earth.sec-c3ai-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-supermicro-fundamentals', "Super Micro Computer SEC Fundamentals",
    "Super Micro Computer SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.", "0001375365", "SMCI", "Super Micro Computer",
    "San Jose AI-server center", 37.338, -121.895,
    ["SMCI", "Super Micro Computer", "AI-servers", "semiconductors", "SEC", "fundamentals"], ['earth.options-supermicro', 'earth.keylevels-supermicro', 'earth.sec-supermicro-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-dell-fundamentals', "Dell Technologies SEC Fundamentals",
    "Dell Technologies SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.", "0001571996", "DELL", "Dell Technologies",
    "Round Rock computing center", 30.508, -97.678,
    ["DELL", "Dell Technologies", "AI-servers", "computing", "SEC", "fundamentals"], ['earth.options-dell', 'earth.keylevels-dell', 'earth.sec-dell-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-arista-networks-fundamentals', "Arista Networks SEC Fundamentals",
    "Arista Networks SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.", "0001596532", "ANET", "Arista Networks",
    "Santa Clara networking center", 37.354, -121.955,
    ["ANET", "Arista Networks", "networking", "AI-infrastructure", "SEC", "fundamentals"], ['earth.options-arista-networks', 'earth.keylevels-arista-networks', 'earth.sec-arista-networks-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-marvell-fundamentals', "Marvell Technology SEC Fundamentals",
    "Marvell Technology SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.", "0001835632", "MRVL", "Marvell Technology",
    "Santa Clara semiconductor center", 37.354, -121.955,
    ["MRVL", "Marvell Technology", "semiconductors", "AI-infrastructure", "SEC", "fundamentals"], ['earth.options-marvell', 'earth.keylevels-marvell', 'earth.sec-marvell-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-lam-research-fundamentals', "Lam Research SEC Fundamentals",
    "Lam Research SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.", "0000707549", "LRCX", "Lam Research",
    "Fremont semiconductor-equipment center", 37.548, -121.988,
    ["LRCX", "Lam Research", "semiconductor-equipment", "AI", "SEC", "fundamentals"], ['earth.options-lam-research', 'earth.keylevels-lam-research', 'earth.sec-lam-research-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-kla-fundamentals', "KLA Corp SEC Fundamentals",
    "KLA Corp SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.", "0000319201", "KLAC", "KLA Corp",
    "Milpitas semiconductor-equipment center", 37.428, -121.907,
    ["KLAC", "KLA Corp", "semiconductor-equipment", "AI", "SEC", "fundamentals"], ['earth.options-kla', 'earth.keylevels-kla', 'earth.sec-kla-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-applovin-fundamentals', "AppLovin SEC Fundamentals",
    "AppLovin SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.", "0001751008", "APP", "AppLovin",
    "Palo Alto advertising-technology center", 37.441, -122.143,
    ["APP", "AppLovin", "advertising", "software", "SEC", "fundamentals"], ['earth.options-applovin', 'earth.keylevels-applovin', 'earth.sec-applovin-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-take-two-fundamentals', "Take-Two Interactive SEC Fundamentals",
    "Take-Two Interactive SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.", "0000946581", "TTWO", "Take-Two Interactive",
    "New York gaming center", 40.706, -74.011,
    ["TTWO", "Take-Two Interactive", "gaming", "entertainment", "SEC", "fundamentals"], ['earth.options-take-two', 'earth.keylevels-take-two', 'earth.sec-take-two-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-lucid-fundamentals', "Lucid Group SEC Fundamentals",
    "Lucid Group SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.", "0001811210", "LCID", "Lucid Group",
    "Newark electric-vehicle center", 37.52, -122.03,
    ["LCID", "Lucid Group", "electric-vehicles", "automobiles", "SEC", "fundamentals"], ['earth.options-lucid', 'earth.keylevels-lucid', 'earth.sec-lucid-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-first-solar-fundamentals', "First Solar SEC Fundamentals",
    "First Solar SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.", "0001274494", "FSLR", "First Solar",
    "Tempe solar center", 33.414, -111.943,
    ["FSLR", "First Solar", "solar", "renewable-energy", "SEC", "fundamentals"], ['earth.options-first-solar', 'earth.keylevels-first-solar', 'earth.sec-first-solar-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-enphase-fundamentals', "Enphase Energy SEC Fundamentals",
    "Enphase Energy SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.", "0001463101", "ENPH", "Enphase Energy",
    "Fremont solar-electronics center", 37.548, -121.988,
    ["ENPH", "Enphase Energy", "solar", "renewable-energy", "SEC", "fundamentals"], ['earth.options-enphase', 'earth.keylevels-enphase', 'earth.sec-enphase-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-oklo-fundamentals', "Oklo SEC Fundamentals",
    "Oklo SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.", "0001849056", "OKLO", "Oklo",
    "Santa Clara nuclear-energy center", 37.354, -121.955,
    ["OKLO", "Oklo", "nuclear-energy", "power", "SEC", "fundamentals"], ['earth.options-oklo', 'earth.keylevels-oklo', 'earth.sec-oklo-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-nuscale-fundamentals', "NuScale Power SEC Fundamentals",
    "NuScale Power SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.", "0001822966", "SMR", "NuScale Power",
    "Portland nuclear-energy center", 45.515, -122.678,
    ["SMR", "NuScale Power", "nuclear-energy", "power", "SEC", "fundamentals"], ['earth.options-nuscale', 'earth.keylevels-nuscale', 'earth.sec-nuscale-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-nano-nuclear-fundamentals', "Nano Nuclear Energy SEC Fundamentals",
    "Nano Nuclear Energy SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.", "0001923891", "NNE", "Nano Nuclear Energy",
    "New York nuclear-energy center", 40.706, -74.011,
    ["NNE", "Nano Nuclear Energy", "nuclear-energy", "power", "SEC", "fundamentals"], ['earth.options-nano-nuclear', 'earth.keylevels-nano-nuclear', 'earth.sec-nano-nuclear-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-ionq-fundamentals', "IonQ SEC Fundamentals",
    "IonQ SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.", "0001824920", "IONQ", "IonQ",
    "College Park quantum-computing center", 38.98, -76.937,
    ["IONQ", "IonQ", "quantum-computing", "technology", "SEC", "fundamentals"], ['earth.options-ionq', 'earth.keylevels-ionq', 'earth.sec-ionq-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-rigetti-fundamentals', "Rigetti Computing SEC Fundamentals",
    "Rigetti Computing SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.", "0001838359", "RGTI", "Rigetti Computing",
    "Berkeley quantum-computing center", 37.871, -122.272,
    ["RGTI", "Rigetti Computing", "quantum-computing", "technology", "SEC", "fundamentals"], ['earth.options-rigetti', 'earth.keylevels-rigetti', 'earth.sec-rigetti-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-dwave-quantum-fundamentals', "D-Wave Quantum SEC Fundamentals",
    "D-Wave Quantum SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.", "0001907982", "QBTS", "D-Wave Quantum",
    "Burnaby quantum-computing center", 49.248, -122.98,
    ["QBTS", "D-Wave Quantum", "quantum-computing", "technology", "SEC", "fundamentals"], ['earth.options-dwave-quantum', 'earth.keylevels-dwave-quantum', 'earth.sec-dwave-quantum-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-quantum-computing-inc-fundamentals', "Quantum Computing Inc SEC Fundamentals",
    "Quantum Computing Inc SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.", "0001758009", "QUBT", "Quantum Computing Inc",
    "Hoboken quantum-computing center", 40.743, -74.032,
    ["QUBT", "Quantum Computing Inc", "quantum-computing", "technology", "SEC", "fundamentals"], ['earth.options-quantum-computing-inc', 'earth.keylevels-quantum-computing-inc', 'earth.sec-quantum-computing-inc-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-ast-spacemobile-fundamentals', "AST SpaceMobile SEC Fundamentals",
    "AST SpaceMobile SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.", "0001780312", "ASTS", "AST SpaceMobile",
    "Midland satellite-connectivity center", 31.997, -102.078,
    ["ASTS", "AST SpaceMobile", "satellites", "communications", "SEC", "fundamentals"], ['earth.options-ast-spacemobile', 'earth.keylevels-ast-spacemobile', 'earth.sec-ast-spacemobile-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-rocket-lab-fundamentals', "Rocket Lab SEC Fundamentals",
    "Rocket Lab SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.", "0001819994", "RKLB", "Rocket Lab",
    "Long Beach space-launch center", 33.77, -118.193,
    ["RKLB", "Rocket Lab", "space", "launch-services", "SEC", "fundamentals"], ['earth.options-rocket-lab', 'earth.keylevels-rocket-lab', 'earth.sec-rocket-lab-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-intuitive-machines-fundamentals', "Intuitive Machines SEC Fundamentals",
    "Intuitive Machines SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.", "0001844452", "LUNR", "Intuitive Machines",
    "Houston lunar-exploration center", 29.76, -95.363,
    ["LUNR", "Intuitive Machines", "space", "lunar-exploration", "SEC", "fundamentals"], ['earth.options-intuitive-machines', 'earth.keylevels-intuitive-machines', 'earth.sec-intuitive-machines-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-plug-power-fundamentals', "Plug Power SEC Fundamentals",
    "Plug Power SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.", "0001093691", "PLUG", "Plug Power",
    "Latham hydrogen center", 42.73, -73.78,
    ["PLUG", "Plug Power", "hydrogen", "renewable-energy", "SEC", "fundamentals"], ['earth.options-plug-power', 'earth.keylevels-plug-power', 'earth.sec-plug-power-filings'],
))
NEWS_AND_TRADING_SOURCES.append(sec_company_facts_source(
    'earth.sec-fuelcell-fundamentals', "FuelCell Energy SEC Fundamentals",
    "FuelCell Energy SEC XBRL fundamentals across revenue, income, assets, cash, debt, equity, and operating cash flow with key levels, MSA, and ticker correlations.", "0000886128", "FCEL", "FuelCell Energy",
    "Danbury fuel-cell center", 41.394, -73.454,
    ["FCEL", "FuelCell Energy", "hydrogen", "renewable-energy", "SEC", "fundamentals"], ['earth.options-fuelcell', 'earth.keylevels-fuelcell', 'earth.sec-fuelcell-filings'],
))
NEWS_AND_TRADING_SOURCES.append(kalshi_source(
    'earth.kalshi-gold-silver-relative-value', 'Kalshi Gold vs Silver Relative Value',
    'Live regulated gold-versus-silver relative-performance prediction markets with probability levels, spreads, open interest, and metals correlations.', 'KXGOLDVSSILVER',
    'New York metals market center', 40.706, -74.011,
    ['gold', 'silver', 'relative-value', 'prediction-markets'], ['earth.keylevels-etf-gld', 'earth.keylevels-etf-slv'],
))
NEWS_AND_TRADING_SOURCES.append(kalshi_source(
    'earth.kalshi-bitcoin-gold-relative-value', 'Kalshi Bitcoin vs Gold Relative Value',
    'Live regulated Bitcoin-versus-gold performance markets with probability key levels, liquidity, turnover, and macro-asset correlations.', 'KXBTCVSGOLD',
    'New York digital-asset market center', 40.706, -74.011,
    ['Bitcoin', 'gold', 'relative-value', 'prediction-markets'], ['earth.keylevels-bitcoin', 'earth.keylevels-etf-gld'],
))
NEWS_AND_TRADING_SOURCES.append(kalshi_source(
    'earth.kalshi-dollar-gold-relative-value', 'Kalshi Dollar vs Gold Relative Value',
    'Live regulated dollar-index-versus-gold performance markets with probability levels and macro/FX correlations.', 'KXDXYVSGOLD',
    'New York macro-asset market center', 40.706, -74.011,
    ['DXY', 'gold', 'dollar', 'prediction-markets'], ['earth.keylevels-etf-gld', 'earth.keylevels-euro-usd'],
))
NEWS_AND_TRADING_SOURCES.append(kalshi_source(
    'earth.kalshi-sp500-breadth-relative-value', 'Kalshi S&P 500 Breadth Relative Value',
    'Live regulated S&P 500 cap-weight versus equal-weight performance markets with breadth/key-level and equity-structure correlations.', 'KXINXVSINXEW',
    'New York equity-index center', 40.706, -74.011,
    ['SP500', 'market-breadth', 'equal-weight', 'prediction-markets'], ['earth.keylevels-etf-spy', 'earth.options-sp500-spy'],
))
NEWS_AND_TRADING_SOURCES.append(kalshi_source(
    'earth.kalshi-nasdaq100-direction', 'Kalshi Nasdaq-100 Direction Markets',
    'Live regulated Nasdaq-100 positive/negative close prediction markets with probability key levels and tech-equity correlations.', 'KXNASDAQ100POS',
    'New York equity-index center', 40.706, -74.011,
    ['Nasdaq100', 'equities', 'direction', 'prediction-markets'], ['earth.keylevels-etf-qqq', 'earth.options-nasdaq-qqq'],
))
NEWS_AND_TRADING_SOURCES.append(kalshi_source(
    'earth.kalshi-nasdaq100-drawdown', 'Kalshi Nasdaq-100 Drawdown Markets',
    'Live regulated Nasdaq-100 monthly minimum/drawdown prediction markets with probability levels and volatility-risk correlations.', 'KXNASDAQ100MINMON',
    'New York equity-index center', 40.706, -74.011,
    ['Nasdaq100', 'drawdown', 'volatility', 'prediction-markets'], ['earth.keylevels-etf-qqq', 'earth.cboe-volatility-term-structure'],
))
NEWS_AND_TRADING_SOURCES.append(kalshi_source(
    'earth.kalshi-treasury-30y-event-yields', 'Kalshi 30Y Treasury Yield Event Markets',
    'Live regulated 30-year Treasury yield event prediction markets with probability levels, long-end rates correlations, and MSA.', 'KX30YRRATEEVENT',
    'Washington rates-risk monitoring center', 38.897, -77.036,
    ['Treasury', '30Y-yield', 'interest-rates', 'prediction-markets'], ['earth.keylevels-treasury-tlt', 'earth.treasury-auction-results'],
))
NEWS_AND_TRADING_SOURCES.append(kalshi_source(
    'earth.kalshi-tesla-delivery-kpi', 'Kalshi Tesla Delivery KPI Markets',
    'Live regulated Tesla delivery/production KPI prediction markets with probability key levels, earnings-event correlations, and positioning context.', 'KXTSLA',
    'Tesla Austin headquarters', 30.267, -97.743,
    ['Tesla', 'deliveries', 'earnings', 'prediction-markets'], ['earth.sec-tesla-fundamentals', 'earth.keylevels-tesla', 'earth.options-tesla'],
))
NEWS_AND_TRADING_SOURCES.append(kalshi_source(
    'earth.kalshi-copper-price-markets', 'Kalshi Copper Price Markets',
    'Live regulated daily copper-price prediction markets with probability levels, industrial-metals correlations, and open-interest context.', 'KXCOPPERD',
    'New York metals market center', 40.706, -74.011,
    ['copper', 'metals', 'commodities', 'prediction-markets'], ['earth.keylevels-copper', 'earth.miningcom-global-news'],
))
NEWS_AND_TRADING_SOURCES.append(kalshi_source(
    'earth.kalshi-bitcoin-milestone-markets', 'Kalshi Bitcoin Milestone Markets',
    'Live regulated Bitcoin price-milestone prediction markets with probability levels, crypto positioning, and macro-liquidity correlations.', 'KXBTC2026250',
    'New York digital-asset market center', 40.706, -74.011,
    ['Bitcoin', 'price-milestones', 'crypto', 'prediction-markets'], ['earth.keylevels-bitcoin', 'earth.kalshi-bitcoin-markets'],
))
NEWS_AND_TRADING_SOURCES.append(kalshi_source(
    'earth.kalshi-ethereum-milestone-markets', 'Kalshi Ethereum Milestone Markets',
    'Live regulated Ethereum price-milestone prediction markets with probability levels, crypto positioning, and macro-liquidity correlations.', 'KXETHABOVE3000BY',
    'New York digital-asset market center', 40.706, -74.011,
    ['Ethereum', 'price-milestones', 'crypto', 'prediction-markets'], ['earth.keylevels-ethereum-etha', 'earth.kalshi-ethereum-markets'],
))
NEWS_AND_TRADING_SOURCES.append(kalshi_source(
    'earth.kalshi-hurricane-risk-markets', 'Kalshi Hurricane Risk Markets',
    'Live regulated hurricane-count and catastrophe-risk prediction markets with probability levels, insurance/energy/agriculture correlations, and seasonal risk context.', 'KXHURRICANE',
    'Miami hurricane-risk monitoring center', 25.761, -80.191,
    ['hurricanes', 'catastrophe-risk', 'insurance', 'prediction-markets'], ['earth.noaa-research-news', 'earth.keylevels-gasoline'],
))
NEWS_AND_TRADING_SOURCES.append(polymarket_source(
    'earth.polymarket-gaza-middleeast-risk', 'Polymarket Gaza & Abraham Accords Risk',
    'Live Gaza/Abraham Accords geopolitical prediction markets with probability levels, regional-risk correlations, liquidity, turnover, and MSA.', 61,
    'Washington Middle East policy center', 38.897, -77.036,
    ['Gaza', 'Abraham-Accords', 'Middle-East', 'prediction-markets'], ['earth.middleeastmonitor-geopolitics', 'earth.polymarket-international-affairs'],
))
NEWS_AND_TRADING_SOURCES.append(polymarket_source(
    'earth.polymarket-middleeast-leadership-risk', 'Polymarket Middle East Leadership Risk',
    'Live Middle East leadership and regime-risk prediction markets with probability levels, oil/geopolitical correlations, and MSA.', 154,
    'Washington Middle East policy center', 38.897, -77.036,
    ['Middle-East', 'leadership-risk', 'geopolitics', 'prediction-markets'], ['earth.middleeastmonitor-geopolitics', 'earth.keylevels-wti-crude'],
))
NEWS_AND_TRADING_SOURCES.append(polymarket_source(
    'earth.polymarket-iran-regime-risk', 'Polymarket Iran Regime Risk',
    'Live Iran regime and escalation prediction markets with probability levels, oil/chokepoint correlations, liquidity, turnover, and MSA.', 78,
    'Washington Iran policy center', 38.897, -77.036,
    ['Iran', 'regime-risk', 'oil', 'prediction-markets'], ['earth.polymarket-iran-conflict-risk', 'earth.keylevels-wti-crude'],
))
NEWS_AND_TRADING_SOURCES.append(polymarket_source(
    'earth.polymarket-ukraine-peace-risk', 'Polymarket Ukraine Peace Deal Risk',
    'Live Ukraine peace-deal prediction markets with probability levels, European energy/grain correlations, liquidity, turnover, and MSA.', 103027,
    'Washington Ukraine policy center', 38.897, -77.036,
    ['Ukraine', 'Russia', 'peace-deal', 'prediction-markets'], ['earth.economist-europe-news', 'earth.keylevels-wheat'],
))
NEWS_AND_TRADING_SOURCES.append(polymarket_source(
    'earth.polymarket-oil-shipping-risk', 'Polymarket Oil Shipping Risk',
    'Live oil-tanker and shipping-disruption prediction markets with probability levels, maritime chokepoint correlations, liquidity, turnover, and MSA.', 103209,
    'Washington maritime-risk monitoring center', 38.897, -77.036,
    ['oil-shipping', 'tankers', 'Houthis', 'prediction-markets'], ['earth.hellenic-shipping-news', 'earth.keylevels-wti-crude'],
))
NEWS_AND_TRADING_SOURCES.append(polymarket_source(
    'earth.polymarket-us-political-risk', 'Polymarket US Political Risk',
    'Live US political-event prediction markets with probability levels, policy-risk correlations, liquidity, turnover, and MSA.', 102786,
    'Washington political-risk center', 38.897, -77.036,
    ['US-politics', 'policy-risk', 'elections', 'prediction-markets'], ['earth.sec-public-announcements', 'earth.polymarket-world-affairs-risk'],
))
NEWS_AND_TRADING_SOURCES.append(polymarket_source(
    'earth.polymarket-us-primary-elections', 'Polymarket US Primary Election Markets',
    'Live US primary-election prediction markets with probability levels, policy/governance correlations, liquidity, turnover, and MSA.', 902,
    'Washington election-risk center', 38.897, -77.036,
    ['primary-elections', 'US-politics', 'governance', 'prediction-markets'], ['earth.polymarket-us-political-risk', 'earth.google-news-central-banks-rates'],
))
NEWS_AND_TRADING_SOURCES.append(polymarket_source(
    'earth.polymarket-congress-speaker-risk', 'Polymarket Congress Speaker Risk',
    'Live congressional speaker/governance prediction markets with probability levels, fiscal-policy correlations, liquidity, turnover, and MSA.', 101616,
    'Washington congressional-risk center', 38.897, -77.036,
    ['Congress', 'Speaker', 'fiscal-policy', 'prediction-markets'], ['earth.treasury-debt-to-penny', 'earth.polymarket-us-political-risk'],
))
NEWS_AND_TRADING_SOURCES.append(polymarket_source(
    'earth.polymarket-uk-political-risk', 'Polymarket UK Political Risk',
    'Live UK cabinet and political-event prediction markets with probability levels, sterling/gilt correlations, liquidity, turnover, and MSA.', 100245,
    'London political-risk center', 51.507, -0.128,
    ['UK-politics', 'cabinet-risk', 'sterling', 'prediction-markets'], ['earth.keylevels-gbpusd', 'earth.cityam-uk-markets'],
))
NEWS_AND_TRADING_SOURCES.append(polymarket_source(
    'earth.polymarket-spain-political-risk', 'Polymarket Spain Political Risk',
    'Live Spain leadership and political-event prediction markets with probability levels, euro-area sovereign-risk correlations, liquidity, turnover, and MSA.', 1382,
    'Madrid political-risk center', 40.416, -3.703,
    ['Spain', 'political-risk', 'euro-area', 'prediction-markets'], ['earth.expansion-spain-markets', 'earth.ecb-euro-yield-10y'],
))
NEWS_AND_TRADING_SOURCES.append(kalshi_source(
    'earth.kalshi-california-gasoline-markets', 'Kalshi California Gasoline Price Markets',
    'Live California gasoline-price prediction markets with probability levels, consumer-inflation correlations, and energy-risk context.', 'KXAAAGASCDCA',
    'California fuel-market center', 34.052, -118.243,
    ['California', 'gasoline', 'fuel-prices', 'prediction-markets'], ['earth.keylevels-gasoline','earth.oilprice-energy-news'],
))
NEWS_AND_TRADING_SOURCES.append(kalshi_source(
    'earth.kalshi-florida-gasoline-markets', 'Kalshi Florida Gasoline Price Markets',
    'Live Florida gasoline-price prediction markets with probability levels, consumer-inflation correlations, and energy-risk context.', 'KXAAAGASCDFL',
    'Florida fuel-market center', 30.332, -81.655,
    ['Florida', 'gasoline', 'fuel-prices', 'prediction-markets'], ['earth.keylevels-gasoline','earth.oilprice-energy-news'],
))
NEWS_AND_TRADING_SOURCES.append(kalshi_source(
    'earth.kalshi-pennsylvania-gasoline-markets', 'Kalshi Pennsylvania Gasoline Price Markets',
    'Live Pennsylvania gasoline-price prediction markets with probability levels, consumer-inflation correlations, and energy-risk context.', 'KXAAAGASCDPA',
    'Pennsylvania fuel-market center', 40.44, -79.996,
    ['Pennsylvania', 'gasoline', 'fuel-prices', 'prediction-markets'], ['earth.keylevels-gasoline','earth.oilprice-energy-news'],
))
NEWS_AND_TRADING_SOURCES.append(kalshi_source(
    'earth.kalshi-illinois-gasoline-markets', 'Kalshi Illinois Gasoline Price Markets',
    'Live Illinois gasoline-price prediction markets with probability levels, consumer-inflation correlations, and energy-risk context.', 'KXAAAGASCDIL',
    'Illinois fuel-market center', 41.878, -87.632,
    ['Illinois', 'gasoline', 'fuel-prices', 'prediction-markets'], ['earth.keylevels-gasoline','earth.oilprice-energy-news'],
))
NEWS_AND_TRADING_SOURCES.append(kalshi_source(
    'earth.kalshi-colorado-gasoline-markets', 'Kalshi Colorado Gasoline Price Markets',
    'Live Colorado gasoline-price prediction markets with probability levels, consumer-inflation correlations, and energy-risk context.', 'KXAAAGASCDCO',
    'Colorado fuel-market center', 39.739, -104.99,
    ['Colorado', 'gasoline', 'fuel-prices', 'prediction-markets'], ['earth.keylevels-gasoline','earth.oilprice-energy-news'],
))
NEWS_AND_TRADING_SOURCES.append(kalshi_source(
    'earth.kalshi-newjersey-gasoline-markets', 'Kalshi New Jersey Gasoline Price Markets',
    'Live New Jersey gasoline-price prediction markets with probability levels, consumer-inflation correlations, and energy-risk context.', 'KXAAAGASCDNJ',
    'New Jersey fuel-market center', 40.735, -74.172,
    ['New-Jersey', 'gasoline', 'fuel-prices', 'prediction-markets'], ['earth.keylevels-gasoline','earth.oilprice-energy-news'],
))
NEWS_AND_TRADING_SOURCES.append(kalshi_source(
    'earth.kalshi-massachusetts-gasoline-markets', 'Kalshi Massachusetts Gasoline Price Markets',
    'Live Massachusetts gasoline-price prediction markets with probability levels, consumer-inflation correlations, and energy-risk context.', 'KXAAAGASCDMA',
    'Massachusetts fuel-market center', 42.36, -71.059,
    ['Massachusetts', 'gasoline', 'fuel-prices', 'prediction-markets'], ['earth.keylevels-gasoline','earth.oilprice-energy-news'],
))
NEWS_AND_TRADING_SOURCES.append(kalshi_source(
    'earth.kalshi-hawaii-gasoline-markets', 'Kalshi Hawaii Gasoline Price Markets',
    'Live Hawaii gasoline-price prediction markets with probability levels, island-logistics correlations, and energy-risk context.', 'KXAAAGASCDHI',
    'Hawaii fuel-market center', 21.306, -157.858,
    ['Hawaii', 'gasoline', 'fuel-prices', 'prediction-markets'], ['earth.keylevels-gasoline','earth.oilprice-energy-news'],
))
NEWS_AND_TRADING_SOURCES.append(kalshi_source(
    'earth.kalshi-naturalgas-price-markets', 'Kalshi Natural Gas Price Markets',
    'Live natural-gas close-price prediction markets with probability levels, energy correlations, liquidity, turnover, and MSA.', 'KXNATGASD',
    'Henry Hub natural-gas center', 29.993, -92.007,
    ['natural-gas', 'energy', 'commodities', 'prediction-markets'], ['earth.keylevels-natural-gas', 'earth.oilprice-energy-news'],
))
NEWS_AND_TRADING_SOURCES.append(kalshi_source(
    'earth.kalshi-wti-price-markets', 'Kalshi WTI Crude Price Markets',
    'Live WTI crude settlement prediction markets with probability levels, energy correlations, liquidity, turnover, and MSA.', 'KXWTI',
    'New York energy market center', 40.706, -74.011,
    ['WTI', 'crude-oil', 'commodities', 'prediction-markets'], ['earth.keylevels-wti-crude', 'earth.oilprice-energy-news'],
))
NEWS_AND_TRADING_SOURCES.append(kalshi_source(
    'earth.kalshi-silver-price-markets', 'Kalshi Silver Price Markets',
    'Live silver close-price prediction markets with probability levels, metals correlations, liquidity, turnover, and MSA.', 'KXSILVERD',
    'New York metals market center', 40.706, -74.011,
    ['silver', 'metals', 'commodities', 'prediction-markets'], ['earth.keylevels-etf-slv', 'earth.oilprice-energy-news'],
))

def hormuz_ships_source(id_, name, description, query, keywords, related_layers,
                        color="#f97316"):
    url = "https://hormuz.data-tracking.net/api/ships" + query
    return contextualize(
        manifest(
            id_, name, description, "maritime", url, "json-mapped", 300000, color, 1000,
            mapping=mapping("mmsi", "latitude", "longitude", label="name", timestamp="timestamp",
                            altitude=None, heading="course", speed="speed"),
            homepage="https://hormuz.data-tracking.net/",
            license_name="Strait of Hormuz Ship Monitor free public JSON API; no key required",
        ),
        "Strait of Hormuz maritime chokepoint", 26.566, 56.250,
        "maritime-chokepoints", "energy-logistics", keywords, related_layers,
    )

NEWS_AND_TRADING_SOURCES.append(hormuz_ships_source(
    'earth.hormuz-strait-live-traffic', 'Strait of Hormuz Live Vessel Traffic',
    'Live vessels inside the Strait of Hormuz tracking zone with positions, speed, course, destination, flag, ship category, and energy-chokepoint correlations.', '?zone=strait',
    ['Strait-of-Hormuz', 'vessels', 'oil-shipping', 'maritime-chokepoint'], ['earth.polymarket-oil-shipping-risk', 'earth.keylevels-wti-crude', 'earth.hellenic-shipping-news'], color='#22d3ee',
))
NEWS_AND_TRADING_SOURCES.append(hormuz_ships_source(
    'earth.hormuz-crude-oil-tankers', 'Hormuz Crude Oil Tankers',
    'Live crude-oil tankers around the Persian Gulf, Gulf of Oman, and Strait of Hormuz with positions, speed, course, destination, flag, and energy-logistics correlations.', '?category=Crude%20Oil%20Tanker',
    ['crude-oil', 'tankers', 'Hormuz', 'energy-logistics'], ['earth.keylevels-wti-crude', 'earth.kalshi-wti-price-markets', 'earth.oilprice-energy-news'], color='#ef4444',
))
NEWS_AND_TRADING_SOURCES.append(hormuz_ships_source(
    'earth.hormuz-oil-chemical-tankers', 'Hormuz Oil/Chemical Tankers',
    'Live oil and chemical tankers around the Strait of Hormuz with positions, course, destination, flag, and refined-products/chemical logistics correlations.', '?category=Oil%2FChemical%20Tanker',
    ['oil-tankers', 'chemicals', 'Hormuz', 'energy-logistics'], ['earth.keylevels-wti-crude', 'earth.oilprice-energy-news'], color='#f97316',
))
NEWS_AND_TRADING_SOURCES.append(hormuz_ships_source(
    'earth.hormuz-oil-products-tankers', 'Hormuz Oil Products Tankers',
    'Live refined-oil-products tankers around the Strait of Hormuz with positions, course, destination, flag, and fuel-supply correlations.', '?category=Oil%20Products%20Tanker',
    ['refined-products', 'tankers', 'gasoline', 'Hormuz'], ['earth.keylevels-gasoline', 'earth.kalshi-naturalgas-price-markets', 'earth.oilprice-energy-news'], color='#facc15',
))
NEWS_AND_TRADING_SOURCES.append(hormuz_ships_source(
    'earth.hormuz-bulk-carriers', 'Hormuz Bulk Carriers',
    'Live dry-bulk carriers around the Strait of Hormuz with positions, course, destination, flag, and commodity-shipping correlations.', '?category=Bulk%20Carrier',
    ['dry-bulk', 'bulk-carriers', 'commodity-shipping', 'Hormuz'], ['earth.keylevels-copper', 'earth.hellenic-shipping-news'], color='#a16207',
))
NEWS_AND_TRADING_SOURCES.append(hormuz_ships_source(
    'earth.hormuz-container-ships', 'Hormuz Container Ships',
    'Live container ships around the Strait of Hormuz with positions, course, destination, flag, and supply-chain correlations.', '?category=Container%20Ship',
    ['containers', 'shipping', 'supply-chain', 'Hormuz'], ['earth.freightwaves-logistics-news', 'earth.splash247-shipping-news'], color='#3b82f6',
))
NEWS_AND_TRADING_SOURCES.append(hormuz_ships_source(
    'earth.hormuz-general-cargo', 'Hormuz General Cargo Ships',
    'Live general-cargo vessels around the Strait of Hormuz with positions, course, destination, flag, and regional-trade correlations.', '?category=General%20Cargo',
    ['general-cargo', 'shipping', 'regional-trade', 'Hormuz'], ['earth.gcaptain-maritime-news', 'earth.seatrade-maritime-news'], color='#22c55e',
))

def hormuz_crossings_source(id_, name, description, query, keywords, related_layers,
                            color="#38bdf8"):
    url = "https://hormuz.data-tracking.net/api/crossings" + query
    return contextualize(
        manifest(
            id_, name, description, "maritime", url, "hormuz-crossings", 300000, color, 500,
            homepage="https://hormuz.data-tracking.net/",
            license_name="Strait of Hormuz Ship Monitor free public JSON API; no key required",
        ),
        "Strait of Hormuz maritime chokepoint", 26.566, 56.250,
        "maritime-chokepoints", "energy-logistics", keywords, related_layers,
    )

NEWS_AND_TRADING_SOURCES.append(hormuz_crossings_source(
    'earth.hormuz-transit-crossings', 'Hormuz Transit Crossings',
    'Detected vessel transits through the Strait of Hormuz with direction, zone sequence, crossing gap, vessel class, tonnage, destination, and energy-chokepoint correlations.', '',
    ['Hormuz', 'transit-crossings', 'oil-shipping', 'maritime-chokepoint'], ['earth.hormuz-strait-live-traffic', 'earth.hormuz-crude-oil-tankers', 'earth.polymarket-oil-shipping-risk', 'earth.keylevels-wti-crude'], color='#38bdf8',
))
NEWS_AND_TRADING_SOURCES.append(hormuz_crossings_source(
    'earth.hormuz-inbound-crossings', 'Hormuz Inbound Crossings',
    'Detected inbound vessel transits from the Gulf of Oman into the Persian Gulf with crossing gaps, vessel class, tonnage, destination, and energy-logistics correlations.', '?direction=inbound',
    ['Hormuz', 'inbound-shipping', 'oil-shipping', 'maritime-chokepoint'], ['earth.hormuz-transit-crossings', 'earth.hormuz-crude-oil-tankers', 'earth.keylevels-wti-crude'], color='#22c55e',
))
NEWS_AND_TRADING_SOURCES.append(hormuz_crossings_source(
    'earth.hormuz-outbound-crossings', 'Hormuz Outbound Crossings',
    'Detected outbound vessel transits from the Persian Gulf toward the Gulf of Oman with crossing gaps, vessel class, tonnage, destination, and energy-logistics correlations.', '?direction=outbound',
    ['Hormuz', 'outbound-shipping', 'oil-shipping', 'maritime-chokepoint'], ['earth.hormuz-transit-crossings', 'earth.hormuz-crude-oil-tankers', 'earth.keylevels-wti-crude'], color='#f97316',
))

def maritime_chokepoint_source(id_, name, description, path, dataset_kind, keywords,
                               related_layers, anchor_label, latitude, longitude,
                               color="#f97316", poll_ms=300000, max_entities=250):
    source = contextualize(
        manifest(
            id_, name, description, "maritime", "https://hormuz.data-tracking.net" + path,
            "maritime-chokepoint", poll_ms, color, max_entities,
            homepage="https://hormuz.data-tracking.net/",
            license_name="CC BY 4.0; UKMTO incident text under Open Government Licence v3.0",
        ),
        anchor_label, latitude, longitude,
        "maritime-chokepoints", "energy-logistics", keywords, related_layers,
    )
    source["x-wwv-source"]["datasetKind"] = dataset_kind
    return source


def bab_ships_source():
    return contextualize(
        manifest(
            "earth.bab-el-mandeb-live-ships", "Bab el-Mandeb Live Ships",
            "Live AIS vessels across the Red Sea, Bab el-Mandeb, and Gulf of Aden monitoring zones with positions, speed, course, destination, flag, ship category, and Suez-route correlations.",
            "maritime", "https://hormuz.data-tracking.net/api/bab/ships", "json-mapped", 300000,
            "#38bdf8", 1000,
            mapping=mapping("mmsi", "latitude", "longitude", label="name", timestamp="timestamp",
                            altitude=None, heading="course", speed="speed"),
            homepage="https://hormuz.data-tracking.net/bab-el-mandeb",
            license_name="CC BY 4.0",
        ),
        "Bab el-Mandeb maritime chokepoint", 12.58, 43.33,
        "maritime-chokepoints", "energy-logistics",
        ["Bab-el-Mandeb", "Red-Sea", "Suez-route", "shipping"],
        ["earth.hormuz-strait-live-traffic", "earth.ukmto-maritime-security-incidents", "earth.keylevels-wti-crude"],
    )

NEWS_AND_TRADING_SOURCES.append(maritime_chokepoint_source(
    'earth.hormuz-24h-flow-summary', 'Hormuz 24h Flow Summary',
    'Live 24-hour Hormuz oil-export barrels, crossing totals, vessel counts, and path distribution for energy-chokepoint trading intelligence.', '/api/summary?hours=24', 'hormuz-summary',
    ['Hormuz', 'oil-flow', 'shipping', 'energy-chokepoint'], ['earth.hormuz-transit-crossings', 'earth.keylevels-wti-crude', 'earth.polymarket-oil-shipping-risk'], 'Strait of Hormuz maritime chokepoint', 26.566, 56.25,
    color='#f97316', poll_ms=300000, max_entities=20,
))
NEWS_AND_TRADING_SOURCES.append(maritime_chokepoint_source(
    'earth.hormuz-daily-oil-exports', 'Hormuz Daily Oil Exports',
    'Daily Hormuz crude and petrochemical export barrels inferred from outbound tanker movements, with flow key levels and oil-market correlations.', '/api/oil_export/daily?days=30', 'hormuz-oil-daily',
    ['Hormuz', 'oil-exports', 'tankers', 'crude-oil'], ['earth.hormuz-24h-flow-summary', 'earth.keylevels-wti-crude', 'earth.kalshi-wti-price-markets'], 'Strait of Hormuz maritime chokepoint', 26.566, 56.25,
    color='#ef4444', poll_ms=3600000, max_entities=60,
))
NEWS_AND_TRADING_SOURCES.append(maritime_chokepoint_source(
    'earth.hormuz-daily-gas-exports', 'Hormuz Daily LNG/LPG Exports',
    'Daily Hormuz LNG and LPG export tonnage inferred from outbound gas-carrier movements, with gas-market correlations.', '/api/gas_export/daily?days=30', 'hormuz-gas-daily',
    ['Hormuz', 'LNG', 'LPG', 'gas-exports'], ['earth.kalshi-naturalgas-price-markets', 'earth.keylevels-natural-gas', 'earth.hormuz-24h-flow-summary'], 'Strait of Hormuz maritime chokepoint', 26.566, 56.25,
    color='#facc15', poll_ms=3600000, max_entities=60,
))
NEWS_AND_TRADING_SOURCES.append(maritime_chokepoint_source(
    'earth.hormuz-daily-dry-cargo', 'Hormuz Daily Dry Cargo Flow',
    'Daily dry-bulk, container, and general-cargo tonnage moving through Hormuz in both directions, with commodity and supply-chain correlations.', '/api/dry_cargo?hours=24', 'hormuz-dry-cargo-daily',
    ['Hormuz', 'dry-bulk', 'containers', 'supply-chain'], ['earth.hormuz-bulk-carriers', 'earth.hormuz-container-ships', 'earth.freightwaves-logistics-news'], 'Strait of Hormuz maritime chokepoint', 26.566, 56.25,
    color='#a16207', poll_ms=3600000, max_entities=60,
))
NEWS_AND_TRADING_SOURCES.append(maritime_chokepoint_source(
    'earth.hormuz-daily-crossing-counts', 'Hormuz Daily Crossing Counts',
    'Daily directional vessel-crossing counts through the Strait of Hormuz for traffic-throttling and disruption monitoring.', '/api/crossings/daily?days=30', 'hormuz-crossing-daily',
    ['Hormuz', 'vessel-crossings', 'shipping-traffic', 'chokepoint'], ['earth.hormuz-transit-crossings', 'earth.hormuz-24h-flow-summary'], 'Strait of Hormuz maritime chokepoint', 26.566, 56.25,
    color='#38bdf8', poll_ms=3600000, max_entities=120,
))
NEWS_AND_TRADING_SOURCES.append(maritime_chokepoint_source(
    'earth.hormuz-daily-crossing-categories', 'Hormuz Daily Crossing Categories',
    'Daily Hormuz crossing counts by vessel category and direction, separating tanker, bulk, container, cargo, and other traffic.', '/api/crossings/daily/by_cat?days=30', 'hormuz-crossing-category-daily',
    ['Hormuz', 'vessel-crossings', 'tankers', 'shipping-mix'], ['earth.hormuz-daily-crossing-counts', 'earth.hormuz-crude-oil-tankers'], 'Strait of Hormuz maritime chokepoint', 26.566, 56.25,
    color='#22d3ee', poll_ms=3600000, max_entities=500,
))
NEWS_AND_TRADING_SOURCES.append(maritime_chokepoint_source(
    'earth.hormuz-sanctioned-vessels', 'Hormuz Sanctioned Vessels',
    'Current sanctioned-vessel matches around Hormuz with OpenSanctions programs, confidence, vessel class, tonnage, and chokepoint presence.', '/api/sanctioned_vessels/list?hours=24', 'hormuz-sanctioned-vessels',
    ['sanctions', 'OFAC', 'tankers', 'Hormuz'], ['earth.hormuz-crude-oil-tankers', 'earth.hormuz-24h-flow-summary', 'earth.polymarket-iran-regime-risk'], 'Strait of Hormuz maritime chokepoint', 26.566, 56.25,
    color='#dc2626', poll_ms=300000, max_entities=200,
))
NEWS_AND_TRADING_SOURCES.append(maritime_chokepoint_source(
    'earth.hormuz-sanctioned-vessel-trend', 'Hormuz Sanctioned Vessel Trend',
    'Daily confirmed and possible sanctioned-vessel sightings around Hormuz for sanctions-evasion and dark-fleet risk monitoring.', '/api/sanctioned_vessels/daily?days=30', 'hormuz-sanctioned-daily',
    ['sanctions', 'dark-fleet', 'tankers', 'Hormuz'], ['earth.hormuz-sanctioned-vessels', 'earth.hormuz-daily-oil-exports'], 'Strait of Hormuz maritime chokepoint', 26.566, 56.25,
    color='#991b1b', poll_ms=3600000, max_entities=60,
))
NEWS_AND_TRADING_SOURCES.append(maritime_chokepoint_source(
    'earth.fujairah-bypass-tanker-calls', 'Fujairah Bypass Tanker Calls',
    'Live tanker calls at the Fujairah Habshan bypass terminal with exact AIS positions, estimated cargo barrels, vessel tonnage, status, and dwell time.', '/api/bypass?hours=24', 'fujairah-bypass-calls',
    ['Fujairah', 'oil-bypass', 'tankers', 'energy-infrastructure'], ['earth.hormuz-daily-oil-exports', 'earth.keylevels-wti-crude', 'earth.hormuz-crude-oil-tankers'], 'Fujairah oil export terminal', 25.2, 56.37,
    color='#fb923c', poll_ms=300000, max_entities=200,
))
NEWS_AND_TRADING_SOURCES.append(maritime_chokepoint_source(
    'earth.global-energy-inventory-monitor', 'Global Energy Inventory Monitor',
    'Aggregated US, European, UK, India, Japan, Korea, and Saudi crude/fuel inventory levels with latest changes and cross-region energy-market correlations.', '/api/inventories/summary', 'energy-inventory-summary',
    ['energy-inventories', 'crude-oil', 'gasoline', 'distillate'], ['earth.eia-weekly-petroleum-balance', 'earth.keylevels-wti-crude', 'earth.keylevels-gasoline'], 'Global energy inventory hubs', 20.0, 0.0,
    color='#84cc16', poll_ms=86400000, max_entities=50,
))
NEWS_AND_TRADING_SOURCES.append(maritime_chokepoint_source(
    'earth.ukmto-maritime-security-incidents', 'UKMTO Maritime Security Incidents',
    'Exact-location UKMTO maritime-security warnings, advisories, hijacks, suspicious activity, projectile incidents, and vessel-affecting events around the Gulf/Red Sea region.', '/api/incidents', 'ukmto-incidents',
    ['UKMTO', 'maritime-security', 'Red-Sea', 'Hormuz'], ['earth.bab-el-mandeb-live-ships', 'earth.hormuz-strait-live-traffic', 'earth.polymarket-iran-conflict-risk'], 'Western Indian Ocean maritime security theater', 16.0, 48.0,
    color='#dc2626', poll_ms=300000, max_entities=150,
))
NEWS_AND_TRADING_SOURCES.append(maritime_chokepoint_source(
    'earth.bab-el-mandeb-24h-flow-summary', 'Bab el-Mandeb 24h Flow Summary',
    'Live 24-hour Bab el-Mandeb oil-flow barrels, northbound/southbound crossings, vessel counts, and Suez-route traffic intelligence.', '/api/bab/summary?hours=24', 'bab-summary',
    ['Bab-el-Mandeb', 'Red-Sea', 'oil-flow', 'Suez-route'], ['earth.bab-el-mandeb-live-ships', 'earth.ukmto-maritime-security-incidents', 'earth.keylevels-wti-crude'], 'Bab el-Mandeb maritime chokepoint', 12.58, 43.33,
    color='#f97316', poll_ms=300000, max_entities=20,
))
NEWS_AND_TRADING_SOURCES.append(maritime_chokepoint_source(
    'earth.bab-el-mandeb-daily-flows', 'Bab el-Mandeb Daily Flows',
    'Daily Bab el-Mandeb oil barrels, gas tons, northbound/southbound crossings, vessel counts, and Suez-route traffic flow.', '/api/bab/daily?days=30', 'bab-daily',
    ['Bab-el-Mandeb', 'Red-Sea', 'oil-flow', 'shipping-traffic'], ['earth.bab-el-mandeb-24h-flow-summary', 'earth.hormuz-daily-oil-exports'], 'Bab el-Mandeb maritime chokepoint', 12.58, 43.33,
    color='#fb923c', poll_ms=3600000, max_entities=60,
))
NEWS_AND_TRADING_SOURCES.append(maritime_chokepoint_source(
    'earth.bab-el-mandeb-crossings', 'Bab el-Mandeb Transit Crossings',
    'Detected northbound and southbound vessel transits through Bab el-Mandeb with zone sequence, crossing gap, vessel class, tonnage, destination, and Suez-route correlations.', '/api/bab/crossings?hours=24', 'bab-crossings',
    ['Bab-el-Mandeb', 'transit-crossings', 'Red-Sea', 'Suez-route'], ['earth.bab-el-mandeb-live-ships', 'earth.ukmto-maritime-security-incidents', 'earth.hormuz-transit-crossings'], 'Bab el-Mandeb maritime chokepoint', 12.58, 43.33,
    color='#38bdf8', poll_ms=300000, max_entities=200,
))
NEWS_AND_TRADING_SOURCES.append(bab_ships_source())
NEWS_AND_TRADING_SOURCES.append(maritime_chokepoint_source(
    'earth.hormuz-zone-vessel-mix', 'Hormuz Zone Vessel Mix',
    'Current vessel counts and aggregate deadweight tonnage by Hormuz monitoring zone and vessel class for congestion, convoy, and disruption analysis.', '/api/ships/by_zone', 'hormuz-zone-vessel-mix',
    ['Hormuz', 'vessel-mix', 'shipping-congestion', 'tankers'], ['earth.hormuz-strait-live-traffic', 'earth.hormuz-24h-flow-summary'], 'Strait of Hormuz maritime chokepoint', 26.566, 56.25,
    color='#22d3ee', poll_ms=300000, max_entities=250,
))
NEWS_AND_TRADING_SOURCES.append(maritime_chokepoint_source(
    'earth.hormuz-crossing-type-mix', 'Hormuz Crossing Type Mix',
    '24-hour directional Hormuz crossings by vessel type, count, aggregate tonnage, and average vessel size for tanker/dry-cargo flow decomposition.', '/api/crossings/by_type?hours=24', 'hormuz-crossing-type-mix',
    ['Hormuz', 'crossing-mix', 'tankers', 'shipping-flow'], ['earth.hormuz-daily-crossing-categories', 'earth.hormuz-transit-crossings'], 'Strait of Hormuz maritime chokepoint', 26.566, 56.25,
    color='#38bdf8', poll_ms=300000, max_entities=100,
))
NEWS_AND_TRADING_SOURCES.append(maritime_chokepoint_source(
    'earth.hormuz-sanctions-exposure-summary', 'Hormuz Sanctions Exposure Summary',
    'Current confirmed and possible sanctioned-vessel exposure around Hormuz, including 24-hour sightings, in-strait presence, and total listed entities.', '/api/sanctioned_vessels/summary?hours=24', 'hormuz-sanctions-summary',
    ['sanctions', 'OFAC', 'dark-fleet', 'Hormuz'], ['earth.hormuz-sanctioned-vessels', 'earth.hormuz-sanctioned-vessel-trend'], 'Strait of Hormuz maritime chokepoint', 26.566, 56.25,
    color='#991b1b', poll_ms=300000, max_entities=20,
))
NEWS_AND_TRADING_SOURCES.append(maritime_chokepoint_source(
    'earth.fujairah-bypass-daily-exports', 'Fujairah Bypass Daily Exports',
    'Daily estimated export barrels and tanker-call counts through the Fujairah bypass terminal, with oil-flow key levels and energy-market correlations.', '/api/bypass?hours=24', 'fujairah-bypass-daily',
    ['Fujairah', 'oil-bypass', 'oil-exports', 'tankers'], ['earth.fujairah-bypass-tanker-calls', 'earth.hormuz-daily-oil-exports', 'earth.keylevels-wti-crude'], 'Fujairah oil export terminal', 25.2, 56.37,
    color='#fb923c', poll_ms=3600000, max_entities=60,
))
NEWS_AND_TRADING_SOURCES.append(maritime_chokepoint_source(
    'earth.fujairah-sts-daily-volumes', 'Fujairah STS Daily Volumes',
    'Daily ship-to-ship transfer barrels and transfer counts around Fujairah/Khor Fakkan for dark-fleet and energy-logistics monitoring.', '/api/bypass?hours=24', 'fujairah-sts-daily',
    ['Fujairah', 'ship-to-ship', 'STS', 'dark-fleet'], ['earth.fujairah-sts-transfers', 'earth.hormuz-sanctioned-vessels', 'earth.hormuz-daily-oil-exports'], 'Fujairah ship-to-ship transfer area', 25.14, 56.54,
    color='#f97316', poll_ms=3600000, max_entities=60,
))
NEWS_AND_TRADING_SOURCES.append(maritime_chokepoint_source(
    'earth.fujairah-sts-transfers', 'Fujairah Ship-to-Ship Transfers',
    'Exact-location live and recent ship-to-ship transfer events around Fujairah/Khor Fakkan with vessel pairs, estimated barrels, duration, closest approach, open status, and sanctions exposure.', '/api/bypass?hours=24', 'fujairah-sts-transfers',
    ['Fujairah', 'ship-to-ship', 'STS', 'dark-fleet'], ['earth.hormuz-sanctioned-vessels', 'earth.ukmto-maritime-security-incidents', 'earth.hormuz-crude-oil-tankers'], 'Fujairah ship-to-ship transfer area', 25.14, 56.54,
    color='#dc2626', poll_ms=300000, max_entities=100,
))
NEWS_AND_TRADING_SOURCES.append(maritime_chokepoint_source(
    'earth.inventory-us-commercial-crude', 'US Commercial Crude Inventories',
    'Weekly US commercial crude-oil inventory history with sequential changes, regional scarcity signals, and WTI correlations.', '/api/inventories/series?key=eia/us/crude_commercial', 'energy-inventory-series',
    ['energy-inventories', 'crude-oil', 'inventory-history'], ['earth.global-energy-inventory-monitor', 'earth.keylevels-wti-crude', 'earth.eia-weekly-crude-stocks'], 'Global energy inventory hubs', 20.0, 0.0,
    color='#84cc16', poll_ms=86400000, max_entities=104,
))
NEWS_AND_TRADING_SOURCES.append(maritime_chokepoint_source(
    'earth.inventory-us-cushing-crude', 'US Cushing Crude Inventories',
    'Weekly Cushing crude-oil inventory history with sequential changes and WTI delivery-point scarcity correlations.', '/api/inventories/series?key=eia/us/cushing', 'energy-inventory-series',
    ['energy-inventories', 'crude-oil', 'inventory-history'], ['earth.global-energy-inventory-monitor', 'earth.keylevels-wti-crude', 'earth.eia-weekly-crude-stocks'], 'Global energy inventory hubs', 20.0, 0.0,
    color='#84cc16', poll_ms=86400000, max_entities=104,
))
NEWS_AND_TRADING_SOURCES.append(maritime_chokepoint_source(
    'earth.inventory-us-distillate', 'US Distillate Inventories',
    'Weekly US distillate inventory history with sequential changes and diesel/heating-oil scarcity correlations.', '/api/inventories/series?key=eia/us/distillate', 'energy-inventory-series',
    ['energy-inventories', 'crude-oil', 'inventory-history'], ['earth.global-energy-inventory-monitor', 'earth.keylevels-wti-crude', 'earth.eia-weekly-crude-stocks'], 'Global energy inventory hubs', 20.0, 0.0,
    color='#84cc16', poll_ms=86400000, max_entities=104,
))
NEWS_AND_TRADING_SOURCES.append(maritime_chokepoint_source(
    'earth.inventory-us-gasoline', 'US Gasoline Inventories',
    'Weekly US gasoline inventory history with sequential changes and refined-fuel scarcity correlations.', '/api/inventories/series?key=eia/us/gasoline', 'energy-inventory-series',
    ['energy-inventories', 'crude-oil', 'inventory-history'], ['earth.global-energy-inventory-monitor', 'earth.keylevels-wti-crude', 'earth.eia-weekly-crude-stocks'], 'Global energy inventory hubs', 20.0, 0.0,
    color='#84cc16', poll_ms=86400000, max_entities=104,
))
NEWS_AND_TRADING_SOURCES.append(maritime_chokepoint_source(
    'earth.inventory-us-spr-crude', 'US Strategic Petroleum Reserve',
    'Weekly US Strategic Petroleum Reserve inventory history with sequential changes and policy-supply correlations.', '/api/inventories/series?key=eia/us/spr', 'energy-inventory-series',
    ['energy-inventories', 'crude-oil', 'inventory-history'], ['earth.global-energy-inventory-monitor', 'earth.keylevels-wti-crude', 'earth.eia-weekly-crude-stocks'], 'Global energy inventory hubs', 20.0, 0.0,
    color='#84cc16', poll_ms=86400000, max_entities=104,
))
NEWS_AND_TRADING_SOURCES.append(maritime_chokepoint_source(
    'earth.inventory-eu-crude', 'EU Crude Inventories',
    'Monthly European Union crude-oil inventory history with sequential changes and regional energy-security correlations.', '/api/inventories/series?key=eurostat/eu/crude', 'energy-inventory-series',
    ['energy-inventories', 'crude-oil', 'inventory-history'], ['earth.global-energy-inventory-monitor', 'earth.keylevels-wti-crude', 'earth.eia-weekly-crude-stocks'], 'Global energy inventory hubs', 20.0, 0.0,
    color='#84cc16', poll_ms=86400000, max_entities=104,
))
NEWS_AND_TRADING_SOURCES.append(maritime_chokepoint_source(
    'earth.inventory-eu-total-oil', 'EU Total Oil Inventories',
    'Monthly European Union total-oil inventory history with sequential changes and regional fuel-security correlations.', '/api/inventories/series?key=eurostat/eu/oil_total', 'energy-inventory-series',
    ['energy-inventories', 'crude-oil', 'inventory-history'], ['earth.global-energy-inventory-monitor', 'earth.keylevels-wti-crude', 'earth.eia-weekly-crude-stocks'], 'Global energy inventory hubs', 20.0, 0.0,
    color='#84cc16', poll_ms=86400000, max_entities=104,
))
NEWS_AND_TRADING_SOURCES.append(maritime_chokepoint_source(
    'earth.inventory-uk-crude', 'UK Crude Inventories',
    'Monthly UK crude-oil inventory history with sequential changes and Brent-market correlations.', '/api/inventories/series?key=jodi/gb/crude', 'energy-inventory-series',
    ['energy-inventories', 'crude-oil', 'inventory-history'], ['earth.global-energy-inventory-monitor', 'earth.keylevels-wti-crude', 'earth.eia-weekly-crude-stocks'], 'Global energy inventory hubs', 20.0, 0.0,
    color='#84cc16', poll_ms=86400000, max_entities=104,
))
NEWS_AND_TRADING_SOURCES.append(maritime_chokepoint_source(
    'earth.inventory-india-crude', 'India Crude Inventories',
    'Monthly India crude-oil inventory history with sequential changes and Asian demand-security correlations.', '/api/inventories/series?key=jodi/in/crude', 'energy-inventory-series',
    ['energy-inventories', 'crude-oil', 'inventory-history'], ['earth.global-energy-inventory-monitor', 'earth.keylevels-wti-crude', 'earth.eia-weekly-crude-stocks'], 'Global energy inventory hubs', 20.0, 0.0,
    color='#84cc16', poll_ms=86400000, max_entities=104,
))
NEWS_AND_TRADING_SOURCES.append(maritime_chokepoint_source(
    'earth.inventory-japan-crude-jodi', 'Japan Crude Inventories (JODI)',
    'Monthly Japan crude-oil inventory history from JODI with sequential changes and Asian energy-security correlations.', '/api/inventories/series?key=jodi/jp/crude', 'energy-inventory-series',
    ['energy-inventories', 'crude-oil', 'inventory-history'], ['earth.global-energy-inventory-monitor', 'earth.keylevels-wti-crude', 'earth.eia-weekly-crude-stocks'], 'Global energy inventory hubs', 20.0, 0.0,
    color='#84cc16', poll_ms=86400000, max_entities=104,
))
NEWS_AND_TRADING_SOURCES.append(maritime_chokepoint_source(
    'earth.inventory-south-korea-crude', 'South Korea Crude Inventories',
    'Monthly South Korea crude-oil inventory history with sequential changes and Northeast Asia energy-security correlations.', '/api/inventories/series?key=jodi/kr/crude', 'energy-inventory-series',
    ['energy-inventories', 'crude-oil', 'inventory-history'], ['earth.global-energy-inventory-monitor', 'earth.keylevels-wti-crude', 'earth.eia-weekly-crude-stocks'], 'Global energy inventory hubs', 20.0, 0.0,
    color='#84cc16', poll_ms=86400000, max_entities=104,
))
NEWS_AND_TRADING_SOURCES.append(maritime_chokepoint_source(
    'earth.inventory-saudi-crude', 'Saudi Arabia Crude Inventories',
    'Monthly Saudi Arabia crude-oil inventory history with sequential changes and OPEC supply-buffer correlations.', '/api/inventories/series?key=jodi/sa/crude', 'energy-inventory-series',
    ['energy-inventories', 'crude-oil', 'inventory-history'], ['earth.global-energy-inventory-monitor', 'earth.keylevels-wti-crude', 'earth.eia-weekly-crude-stocks'], 'Global energy inventory hubs', 20.0, 0.0,
    color='#84cc16', poll_ms=86400000, max_entities=104,
))
NEWS_AND_TRADING_SOURCES.append(maritime_chokepoint_source(
    'earth.inventory-japan-crude-paj', 'Japan Crude Inventories (PAJ)',
    'Monthly Japan crude-oil inventory history from PAJ with sequential changes and refinery-demand correlations.', '/api/inventories/series?key=paj/jp/crude', 'energy-inventory-series',
    ['energy-inventories', 'crude-oil', 'inventory-history'], ['earth.global-energy-inventory-monitor', 'earth.keylevels-wti-crude', 'earth.eia-weekly-crude-stocks'], 'Global energy inventory hubs', 20.0, 0.0,
    color='#84cc16', poll_ms=86400000, max_entities=104,
))

def dwell_source(id_, name, description, series_id, keywords, related_layers,
                 anchor_label, latitude, longitude, color="#0ea5e9",
                 poll_ms=3600000, max_entities=180):
    url = "https://the-dwell.com/api/v1/series/" + series_id + ".json"
    return contextualize(
        manifest(
            id_, name, description, "logistics", url, "dwell-port-logistics", poll_ms,
            color, max_entities, homepage="https://the-dwell.com/",
            license_name="Free to use and republish with attribution; underlying figures are public records",
        ),
        anchor_label, latitude, longitude,
        "port-logistics", "supply-chain", keywords, related_layers,
    )

NEWS_AND_TRADING_SOURCES.append(dwell_source(
    'earth.us-import-friction-board', 'US Import Friction Board',
    'Composite US import-friction board tracking ships awaiting berth, port truck planning time, container volume, and broad supply-chain congestion conditions.', 'friction/import-friction',
    ['port-congestion', 'supply-chain', 'imports', 'shipping'], ['earth.us-ships-awaiting-berth', 'earth.freightwaves-logistics-news'], 'US container-port system', 39.8, -98.6, color='#f97316',
))
NEWS_AND_TRADING_SOURCES.append(dwell_source(
    'earth.port-la-long-beach-congestion', 'LA/Long Beach Port Congestion',
    'Composite LA/Long Beach import-friction read combining ship queues, truck planning time, loaded imports, and trailing-normal congestion context.', 'port/la-long-beach',
    ['LA', 'Long-Beach', 'port-congestion', 'transpacific'], ['earth.la-long-beach-ships-awaiting-berth', 'earth.la-long-beach-truck-planning-index', 'earth.freightwaves-logistics-news'], 'Port of Los Angeles/Long Beach', 33.75, -118.2, color='#ef4444',
))
NEWS_AND_TRADING_SOURCES.append(dwell_source(
    'earth.port-new-york-new-jersey-congestion', 'NY/NJ Port Congestion',
    'Composite New York/New Jersey port congestion read combining truck planning time, loaded imports, and trailing-normal supply-chain context.', 'port/new-york-new-jersey',
    ['NY-NJ', 'port-congestion', 'containers', 'trucking'], ['earth.new-york-new-jersey-truck-planning-index', 'earth.freightwaves-logistics-news'], 'Port of New York and New Jersey', 40.68, -74.02, color='#f97316',
))
NEWS_AND_TRADING_SOURCES.append(dwell_source(
    'earth.port-savannah-congestion', 'Savannah Port Congestion',
    'Composite Savannah port congestion read combining ship queues, loaded imports, and trailing-normal supply-chain context.', 'port/savannah',
    ['Savannah', 'port-congestion', 'containers', 'shipping'], ['earth.savannah-ships-awaiting-berth', 'earth.freightwaves-logistics-news'], 'Port of Savannah', 32.08, -81.09, color='#facc15',
))
NEWS_AND_TRADING_SOURCES.append(dwell_source(
    'earth.us-ships-awaiting-berth', 'US Ships Awaiting Berth',
    'Weekly count of container ships awaiting berth across all tracked US ports, with rolling key levels and supply-chain congestion correlations.', 'waiting/all-us',
    ['ships-at-anchor', 'port-congestion', 'supply-chain', 'containers'], ['earth.us-import-friction-board', 'earth.splash247-shipping-news'], 'US container-port system', 39.8, -98.6, color='#38bdf8',
))
NEWS_AND_TRADING_SOURCES.append(dwell_source(
    'earth.la-long-beach-ships-awaiting-berth', 'LA/Long Beach Ships Awaiting Berth',
    'Weekly count of container ships awaiting berth at LA/Long Beach, with rolling congestion key levels and transpacific supply-chain correlations.', 'waiting/la-long-beach',
    ['LA', 'Long-Beach', 'ships-at-anchor', 'transpacific'], ['earth.port-la-long-beach-congestion', 'earth.bab-el-mandeb-live-ships'], 'Port of Los Angeles/Long Beach', 33.75, -118.2, color='#38bdf8',
))
NEWS_AND_TRADING_SOURCES.append(dwell_source(
    'earth.savannah-ships-awaiting-berth', 'Savannah Ships Awaiting Berth',
    'Weekly count of container ships awaiting berth at Savannah, with rolling congestion key levels and US East Coast supply-chain correlations.', 'waiting/savannah',
    ['Savannah', 'ships-at-anchor', 'port-congestion', 'containers'], ['earth.port-savannah-congestion', 'earth.freightwaves-logistics-news'], 'Port of Savannah', 32.08, -81.09, color='#38bdf8',
))
NEWS_AND_TRADING_SOURCES.append(dwell_source(
    'earth.us-ships-at-anchor-by-coast', 'US Ships at Anchor by Coast',
    'Weekly ships-at-anchor counts for West, East, Gulf, and all US coasts, enabling regional congestion comparison and supply-chain risk monitoring.', 'waiting/by-coast',
    ['ships-at-anchor', 'coastal-shipping', 'port-congestion', 'supply-chain'], ['earth.us-ships-awaiting-berth', 'earth.splash247-shipping-news'], 'US coastal container-port system', 39.8, -98.6, color='#22d3ee',
))
NEWS_AND_TRADING_SOURCES.append(dwell_source(
    'earth.la-long-beach-truck-planning-index', 'LA/Long Beach Truck Planning Index',
    'Monthly truck planning-time index for LA/Long Beach, measuring highway reliability and port-area trucking friction relevant to importers and retailers.', 'pti/la-long-beach',
    ['trucking', 'LA', 'Long-Beach', 'supply-chain'], ['earth.port-la-long-beach-congestion', 'earth.freightwaves-logistics-news'], 'Port of Los Angeles/Long Beach', 33.75, -118.2, color='#a16207',
))
NEWS_AND_TRADING_SOURCES.append(dwell_source(
    'earth.new-york-new-jersey-truck-planning-index', 'NY/NJ Truck Planning Index',
    'Monthly truck planning-time index for New York/New Jersey, measuring highway reliability and port-area trucking friction relevant to importers and retailers.', 'pti/new-york-new-jersey',
    ['trucking', 'NY-NJ', 'supply-chain', 'containers'], ['earth.port-new-york-new-jersey-congestion', 'earth.freightwaves-logistics-news'], 'Port of New York and New Jersey', 40.68, -74.02, color='#a16207',
))
NEWS_AND_TRADING_SOURCES.append(dwell_source(
    'earth.los-angeles-import-container-dwell', 'Los Angeles Import Container Dwell',
    'Daily share of import containers dwelling nine days or longer at the Port of Los Angeles, with aging-container and terminal-congestion correlations.', 'boxdwell/los-angeles-import-containers',
    ['container-dwell', 'Los-Angeles', 'port-congestion', 'terminal-operations'], ['earth.port-la-long-beach-congestion', 'earth.la-long-beach-ships-awaiting-berth'], 'Port of Los Angeles', 33.73, -118.26, color='#ef4444',
))
NEWS_AND_TRADING_SOURCES.append(dwell_source(
    'earth.la-long-beach-rail-container-dwell', 'LA/Long Beach Rail Container Dwell',
    'Daily rail-container dwell shares for Los Angeles and Long Beach terminals, tracking intermodal congestion and inland supply-chain friction.', 'boxdwell/rail-dwell-la-long-beach',
    ['rail-dwell', 'intermodal', 'LA', 'Long-Beach'], ['earth.los-angeles-import-container-dwell', 'earth.freightwaves-logistics-news'], 'Port of Los Angeles/Long Beach', 33.75, -118.2, color='#f97316',
))
NEWS_AND_TRADING_SOURCES.append(dwell_source(
    'earth.us-container-port-volumes', 'US Container Port Volumes',
    'Monthly loaded-import TEU volumes across the busiest US container ports, with rolling volume key levels and trade-demand correlations.', 'busiest/us-container-ports',
    ['container-volumes', 'TEU', 'imports', 'trade-demand'], ['earth.us-empty-container-share', 'earth.freightwaves-logistics-news'], 'US container-port system', 39.8, -98.6, color='#22c55e',
))
NEWS_AND_TRADING_SOURCES.append(dwell_source(
    'earth.us-empty-container-share', 'US Empty Container Share',
    'Monthly empty-container share by US port, tracking equipment imbalances, export weakness, repositioning pressure, and supply-chain efficiency.', 'empty/us-container-ports',
    ['empty-containers', 'equipment-imbalance', 'trade', 'shipping'], ['earth.us-container-port-volumes', 'earth.splash247-shipping-news'], 'US container-port system', 39.8, -98.6, color='#84cc16',
))
NEWS_AND_TRADING_SOURCES.append(dwell_source(
    'earth.los-angeles-import-values', 'Los Angeles Import Values',
    'Monthly customs value of goods imported through the Port of Los Angeles, with commodity-mix context and consumer/industrial demand correlations.', 'imports/los-angeles',
    ['imports', 'customs-value', 'Los-Angeles', 'trade-demand'], ['earth.us-container-port-volumes', 'earth.port-la-long-beach-congestion'], 'Port of Los Angeles', 33.73, -118.26, color='#22c55e',
))
NEWS_AND_TRADING_SOURCES.append(dwell_source(
    'earth.us-average-vessel-dwell', 'US Average Vessel Dwell History',
    'Historical average vessel dwell time at berth across US ports through the final published 2023 reading, with rolling port-efficiency key levels and maritime supply-chain baseline correlations.', 'dwell/us-average',
    ['vessel-dwell', 'port-efficiency', 'shipping', 'supply-chain'], ['earth.us-import-friction-board', 'earth.us-ships-awaiting-berth'], 'US container-port system', 39.8, -98.6, color='#38bdf8',
))

def faa_airport_source(id_, name, description, event_kind, keywords, related_layers,
                       color="#f97316"):
    source = contextualize(
        manifest(
            id_, name, description, "aviation", "https://nasstatus.faa.gov/api/airport-events",
            "faa-airport-events", 60000, color, 500,
            homepage="https://nasstatus.faa.gov/", license_name="US government public data",
        ),
        "US National Airspace System", 39.8, -98.6,
        "aviation-logistics", "transportation", keywords, related_layers,
    )
    source["x-wwv-source"]["eventKind"] = event_kind
    return source


def hazard_context_source(id_, name, description, category, url, fmt, poll_ms, color,
                          max_entities, keywords, related_layers, anchor_label, latitude, longitude,
                          mapping_spec=None, array_path=None, license_name="public/open data", homepage=None):
    return contextualize(
        manifest(
            id_, name, description, category, url, fmt, poll_ms, color, max_entities,
            mapping=mapping_spec, array_path=array_path, license_name=license_name, homepage=homepage,
        ),
        anchor_label, latitude, longitude, "physical-hazards", "risk-intelligence",
        keywords, related_layers,
    )

NEWS_AND_TRADING_SOURCES.append(faa_airport_source(
    'earth.faa-active-airport-events', 'FAA Active Airport Events',
    'All active FAA National Airspace System airport events including ground stops, ground delay programs, closures, delays, deicing, NOTAM restrictions, and runway configurations.', 'all',
    ['FAA', 'airport-events', 'aviation-logistics', 'ground-delays'], ['earth.adsb-chicago-ord-cargo-traffic', 'earth.adsb-newyork-jfk-cargo-traffic', 'earth.google-news-shipping-supply-chain'], color='#f97316',
))
NEWS_AND_TRADING_SOURCES.append(faa_airport_source(
    'earth.faa-ground-stops', 'FAA Ground Stops',
    'Currently active FAA ground stops with airport, reason, facility scope, timing, and aviation-logistics disruption correlations.', 'ground-stops',
    ['FAA', 'ground-stops', 'aviation-disruption', 'airport-logistics'], ['earth.faa-active-airport-events', 'earth.adsb-newyork-jfk-cargo-traffic'], color='#dc2626',
))
NEWS_AND_TRADING_SOURCES.append(faa_airport_source(
    'earth.faa-ground-delay-programs', 'FAA Ground Delay Programs',
    'Currently active FAA ground delay programs with average/maximum delay minutes, impacting condition, facility scope, timing, and aviation-flow correlations.', 'ground-delays',
    ['FAA', 'ground-delay', 'aviation-disruption', 'airport-logistics'], ['earth.faa-active-airport-events', 'earth.adsb-losangeles-lax-cargo-traffic'], color='#ef4444',
))
NEWS_AND_TRADING_SOURCES.append(faa_airport_source(
    'earth.faa-arrival-delays', 'FAA Arrival Delays',
    'Currently active FAA arrival-delay events with delay ranges, trends, reasons, and airport logistics correlations.', 'arrival-delays',
    ['FAA', 'arrival-delays', 'aviation-disruption', 'airport-logistics'], ['earth.faa-active-airport-events'], color='#f97316',
))
NEWS_AND_TRADING_SOURCES.append(faa_airport_source(
    'earth.faa-departure-delays', 'FAA Departure Delays',
    'Currently active FAA departure-delay events with delay ranges, trends, reasons, and airport logistics correlations.', 'departure-delays',
    ['FAA', 'departure-delays', 'aviation-disruption', 'airport-logistics'], ['earth.faa-active-airport-events', 'earth.adsb-ontario-ca-cargo-traffic'], color='#facc15',
))
NEWS_AND_TRADING_SOURCES.append(faa_airport_source(
    'earth.faa-deicing-operations', 'FAA Deicing Operations',
    'Currently active FAA airport deicing operations with event timing, expiration, winter-weather, and aviation-logistics correlations.', 'deicing',
    ['FAA', 'deicing', 'winter-weather', 'aviation-logistics'], ['earth.noaa-nws-active-alerts', 'earth.faa-active-airport-events'], color='#38bdf8',
))
NEWS_AND_TRADING_SOURCES.append(faa_airport_source(
    'earth.faa-runway-configurations', 'FAA Runway Configurations',
    'Current FAA airport runway configurations and arrival rates for active-event airports, supporting capacity and aviation-flow analysis.', 'runway-config',
    ['FAA', 'runways', 'airport-capacity', 'aviation-logistics'], ['earth.faa-active-airport-events', 'earth.faa-ground-delay-programs'], color='#22d3ee',
))
NEWS_AND_TRADING_SOURCES.append(faa_airport_source(
    'earth.faa-freeform-notams', 'FAA Freeform Airport NOTAMs',
    'Current free-form FAA airport NOTAM restrictions and closure-like operational notices with airport, timing, restriction text, and aviation-logistics correlations.', 'freeform-notams',
    ['FAA', 'NOTAM', 'airport-closures', 'aviation-logistics'], ['earth.faa-active-airport-events', 'earth.adsb-losangeles-lax-cargo-traffic'], color='#a16207',
))
NEWS_AND_TRADING_SOURCES.append(hazard_context_source(
    'earth.usgs-earthquakes-latest-hour', 'USGS Earthquakes Latest Hour',
    'All detected earthquakes worldwide in the latest hour from the USGS earthquake GeoJSON feed, including magnitude, depth, tsunami flag, significance, and exact epicenter.', "natural-disaster", 'https://earthquake.usgs.gov/earthquakes/feed/v1.0/summary/all_hour.geojson', "geojson", 60000, "#ef4444", 1000,
    ['earthquakes', 'seismic-risk', 'infrastructure', 'insurance'], ['earth.nasa-eonet-events', 'earth.noaa-nws-active-alerts'], "Global seismic risk", 20.0, 0.0,
    homepage="https://earthquake.usgs.gov/",
))
NEWS_AND_TRADING_SOURCES.append(hazard_context_source(
    'earth.usgs-m25-earthquakes-day', 'USGS M2.5+ Earthquakes Day',
    'Magnitude 2.5+ earthquakes worldwide in the latest day from USGS, including magnitude, depth, tsunami flag, significance, and exact epicenter.', "natural-disaster", 'https://earthquake.usgs.gov/earthquakes/feed/v1.0/summary/2.5_day.geojson', "geojson", 300000, "#ef4444", 1000,
    ['earthquakes', 'seismic-risk', 'supply-chain', 'insurance'], ['earth.usgs-earthquakes-latest-hour', 'earth.nasa-eonet-events'], "Global seismic risk", 20.0, 0.0,
    homepage="https://earthquake.usgs.gov/",
))
NEWS_AND_TRADING_SOURCES.append(hazard_context_source(
    'earth.usgs-m45-earthquakes-week', 'USGS M4.5+ Earthquakes Week',
    'Magnitude 4.5+ earthquakes worldwide in the latest week from USGS, including exact epicenters, tsunami flags, significance, and infrastructure-risk correlations.', "natural-disaster", 'https://earthquake.usgs.gov/earthquakes/feed/v1.0/summary/4.5_week.geojson', "geojson", 300000, "#ef4444", 1000,
    ['earthquakes', 'seismic-risk', 'ports', 'infrastructure'], ['earth.usgs-m25-earthquakes-day', 'earth.gdacs-alerts'], "Global seismic risk", 20.0, 0.0,
    homepage="https://earthquake.usgs.gov/",
))
NEWS_AND_TRADING_SOURCES.append(hazard_context_source(
    'earth.usgs-significant-earthquakes-week', 'USGS Significant Earthquakes Week',
    'Significant earthquakes worldwide in the latest week from USGS, including impact, felt reports, tsunami flag, alert level, and exact epicenter.', "natural-disaster", 'https://earthquake.usgs.gov/earthquakes/feed/v1.0/summary/significant_week.geojson', "geojson", 300000, "#ef4444", 500,
    ['significant-earthquakes', 'seismic-risk', 'insurance', 'infrastructure'], ['earth.usgs-m45-earthquakes-week', 'earth.gdacs-alerts'], "Global seismic risk", 20.0, 0.0,
    homepage="https://earthquake.usgs.gov/",
))
NEWS_AND_TRADING_SOURCES.append(hazard_context_source(
    'earth.usgs-significant-earthquakes-month', 'USGS Significant Earthquakes Month',
    'Significant earthquakes worldwide in the latest month from USGS, including impact, felt reports, tsunami flag, alert level, and exact epicenter.', "natural-disaster", 'https://earthquake.usgs.gov/earthquakes/feed/v1.0/summary/significant_month.geojson', "geojson", 3600000, "#ef4444", 500,
    ['significant-earthquakes', 'seismic-risk', 'insurance', 'infrastructure'], ['earth.usgs-significant-earthquakes-week', 'earth.gdacs-alerts'], "Global seismic risk", 20.0, 0.0,
    homepage="https://earthquake.usgs.gov/",
))
NEWS_AND_TRADING_SOURCES.append(hazard_context_source(
    'earth.usgs-elevated-volcano-alerts', 'USGS Elevated Volcano Alerts',
    'Currently elevated US volcanoes with exact coordinates, aviation color code, ground alert level, CAP severity/certainty/urgency, observatory, and latest notice links.', 'natural-disaster', 'https://volcanoes.usgs.gov/hans-public/api/volcano/getCapElevated', 'json-mapped', 3600000, '#dc2626', 500,
    ['volcanoes', 'aviation-hazard', 'natural-disaster', 'insurance'], ['earth.nasa-eonet-events', 'earth.gdacs-alerts'], 'US volcano monitoring network', 38.0, -112.0,
    mapping_spec=mapping('vnum', 'latitude', 'longitude', label='volcano_name_appended', timestamp='sent_date_cap', altitude='elevation_meters'), homepage='https://www.usgs.gov/volcanoes',
))
NEWS_AND_TRADING_SOURCES.append(hazard_context_source(
    'earth.usgs-monitored-volcano-network', 'USGS Monitored Volcano Network',
    'Complete USGS-monitored US volcano network with exact coordinates, region, elevation, observatory, threat category, and volcano reference links.', 'natural-disaster', 'https://volcanoes.usgs.gov/hans-public/api/volcano/getUSVolcanoes', 'json-mapped', 86400000, '#f97316', 500,
    ['volcanoes', 'monitoring-network', 'natural-disaster', 'aviation-hazard'], ['earth.usgs-elevated-volcano-alerts', 'earth.nasa-eonet-events'], 'US volcano monitoring network', 38.0, -112.0,
    mapping_spec=mapping('vnum', 'latitude', 'longitude', label='volcano_name', altitude='elevation_meters'), homepage='https://www.usgs.gov/volcanoes',
))

def space_weather_source(id_, name, description, url, dataset_kind, keywords, related_layers,
                         color="#a855f7", max_entities=100):
    source = contextualize(
        manifest(id_, name, description, "infrastructure", url, "space-weather", 300000, color,
                 max_entities, homepage="https://www.swpc.noaa.gov/", license_name="NOAA public data"),
        "NOAA Space Weather Prediction Center", 40.0, -105.3,
        "space-weather", "critical-infrastructure", keywords, related_layers,
    )
    source["x-wwv-source"]["datasetKind"] = dataset_kind
    return source

NEWS_AND_TRADING_SOURCES.append(space_weather_source(
    'earth.noaa-goes-xray-flux', 'NOAA GOES X-ray Solar Flare Flux',
    'Live GOES solar X-ray flux by energy band with flare class, seven-day maximum, radio-blackout and power-grid risk correlations.', 'https://services.swpc.noaa.gov/json/goes/primary/xrays-7-day.json', 'xray-flux',
    ['solar-flare', 'space-weather', 'power-grid', 'radio-blackout'], ['earth.noaa-aurora-ovation', 'earth.wri-power-plants'], color='#f97316', max_entities=20,
))
NEWS_AND_TRADING_SOURCES.append(space_weather_source(
    'earth.noaa-planetary-k-index', 'NOAA Planetary K-index',
    'Live planetary K-index geomagnetic-storm conditions with current/estimated Kp, 24-hour maximum, storm level, power-grid and satellite-drag correlations.', 'https://services.swpc.noaa.gov/json/planetary_k_index_1m.json', 'kp-index',
    ['geomagnetic-storm', 'space-weather', 'power-grid', 'satellites'], ['earth.noaa-aurora-ovation', 'earth.wri-power-plants'], color='#a855f7', max_entities=10,
))
NEWS_AND_TRADING_SOURCES.append(space_weather_source(
    'earth.noaa-space-weather-alerts', 'NOAA Space Weather Alerts',
    'Latest NOAA Space Weather Prediction Center alerts, warnings, watches, and threshold crossings affecting satellites, power grids, aviation, and radio communications.', 'https://services.swpc.noaa.gov/products/alerts.json', 'alerts',
    ['space-weather', 'alerts', 'satellites', 'critical-infrastructure'], ['earth.noaa-planetary-k-index', 'earth.noaa-goes-xray-flux', 'earth.wri-power-plants'], color='#dc2626', max_entities=100,
))
NEWS_AND_TRADING_SOURCES.append(hazard_context_source(
    'earth.nhc-active-tropical-cyclones', 'NHC Active Tropical Cyclones',
    'Currently active Atlantic and Pacific tropical cyclones from the National Hurricane Center with classification, intensity, pressure, movement, exact position, and advisory-product metadata.', 'natural-disaster', 'https://www.nhc.noaa.gov/CurrentStorms.json', 'json-mapped', 300000, '#f97316', 100,
    ['hurricanes', 'tropical-cyclones', 'energy-infrastructure', 'insurance'], ['earth.kalshi-hurricane-risk-markets', 'earth.noaa-nws-active-alerts'], 'Atlantic hurricane basin', 25.0, -75.0,
    mapping_spec=mapping('id', 'latitudeNumeric', 'longitudeNumeric', label='name', timestamp='lastUpdate'), array_path='activeStorms', homepage='https://www.nhc.noaa.gov/',
))
NEWS_AND_TRADING_SOURCES.append(rss_news_source(
    'earth.nhc-atlantic-tropical-outlook', 'NHC Atlantic Tropical Cyclone Outlook',
    'National Hurricane Center Atlantic tropical cyclone outlooks, advisories, watches, warnings, and disturbance intelligence for energy, insurance, shipping, and disaster-risk correlation.', "https://www.nhc.noaa.gov/index-at.xml", "natural-disaster",
    "NHC tropical basin", 25.0, -75.0, "tropical-cyclones", "insurance-risk",
    ['hurricanes','tropical-cyclones','weather-risk','insurance'], ['earth.nhc-active-tropical-cyclones','earth.kalshi-hurricane-risk-markets','earth.noaa-nws-active-alerts'], color="#f97316",
))
NEWS_AND_TRADING_SOURCES.append(rss_news_source(
    'earth.nhc-east-pacific-tropical-outlook', 'NHC East Pacific Tropical Cyclone Outlook',
    'National Hurricane Center Eastern Pacific tropical cyclone outlooks, advisories, watches, warnings, and disturbance intelligence for Mexico/US West Coast risk correlation.', "https://www.nhc.noaa.gov/index-ep.xml", "natural-disaster",
    "NHC tropical basin", 15.0, -110.0, "tropical-cyclones", "insurance-risk",
    ['hurricanes','tropical-cyclones','weather-risk','insurance'], ['earth.nhc-active-tropical-cyclones','earth.kalshi-hurricane-risk-markets','earth.noaa-nws-active-alerts'], color="#f97316",
))
NEWS_AND_TRADING_SOURCES.append(rss_news_source(
    'earth.nhc-central-pacific-tropical-outlook', 'NHC Central Pacific Tropical Cyclone Outlook',
    'Central Pacific Hurricane Center tropical cyclone outlooks, advisories, watches, warnings, and disturbance intelligence for Hawaii and Pacific logistics risk correlation.', "https://www.nhc.noaa.gov/index-cp.xml", "natural-disaster",
    "NHC tropical basin", 20.0, -157.0, "tropical-cyclones", "insurance-risk",
    ['hurricanes','tropical-cyclones','weather-risk','insurance'], ['earth.nhc-active-tropical-cyclones','earth.kalshi-hurricane-risk-markets','earth.noaa-nws-active-alerts'], color="#f97316",
))

def nws_weather_source(id_, name, description, anchor_label, latitude, longitude, grid_url,
                       asset_class, keywords, related_layers, color="#60a5fa"):
    return contextualize(
        manifest(id_, name, description, "economic", grid_url, "nws-weather", 1800000, color, 14,
                 homepage="https://www.weather.gov/", license_name="US government public data"),
        anchor_label, latitude, longitude, "commodity-weather", asset_class, keywords, related_layers,
    )

NEWS_AND_TRADING_SOURCES.append(nws_weather_source(
    'earth.nws-iowa-corn-weather', 'Iowa Corn Belt Weather Forecast',
    'National Weather Service seven-day forecast for the Iowa Corn Belt crop-production hub with temperature, precipitation probability, storm/freeze/heat risk, crop exposure, and agricultural correlations.', 'Iowa Corn Belt crop hub', 41.58, -93.62,
    'https://api.weather.gov/gridpoints/DMX/73,49/forecast', 'agricultural-commodity', ['corn', 'soybeans', 'crop-weather', 'agriculture'], ['earth.keylevels-corn', 'earth.usda-nass-news'], color='#84cc16',
))
NEWS_AND_TRADING_SOURCES.append(nws_weather_source(
    'earth.nws-kansas-wheat-weather', 'Kansas Wheat Belt Weather Forecast',
    'National Weather Service seven-day forecast for the Kansas wheat-production hub with temperature, precipitation probability, storm/freeze/heat risk, crop exposure, and wheat-market correlations.', 'Kansas wheat production hub', 37.69, -97.34,
    'https://api.weather.gov/gridpoints/ICT/62,34/forecast', 'agricultural-commodity', ['wheat', 'crop-weather', 'agriculture', 'freeze-risk'], ['earth.keylevels-wheat', 'earth.usda-nass-news'], color='#facc15',
))
NEWS_AND_TRADING_SOURCES.append(nws_weather_source(
    'earth.nws-ercot-texas-weather', 'ERCOT Texas Power-Demand Weather Forecast',
    'National Weather Service seven-day forecast for the ERCOT Texas power-demand hub with cooling/heating degree implications, storm risk, grid stress, natural-gas and power correlations.', 'ERCOT Texas power-demand hub', 32.78, -96.8,
    'https://api.weather.gov/gridpoints/FWD/89,104/forecast', 'energy-commodity', ['ERCOT', 'power', 'natural-gas', 'cooling-demand'], ['earth.keylevels-natural-gas', 'earth.ercot-system-demand'], color='#f97316',
))
NEWS_AND_TRADING_SOURCES.append(nws_weather_source(
    'earth.nws-pjm-chicago-weather', 'PJM Chicago Power-Demand Weather Forecast',
    'National Weather Service seven-day forecast for the Chicago/PJM power-demand hub with heating/cooling implications, storm disruption risk, power and natural-gas correlations.', 'Chicago PJM power-demand hub', 41.88, -87.63,
    'https://api.weather.gov/gridpoints/LOT/76,73/forecast', 'energy-commodity', ['PJM', 'power', 'natural-gas', 'heating-demand'], ['earth.keylevels-natural-gas', 'earth.wri-power-plants'], color='#60a5fa',
))
NEWS_AND_TRADING_SOURCES.append(nws_weather_source(
    'earth.nws-california-power-weather', 'California Power-Demand Weather Forecast',
    'National Weather Service seven-day forecast for California power-demand and solar/grid operations with heat, wildfire-weather, cooling-demand, hydro and grid-stress correlations.', 'California power-demand hub', 38.58, -121.49,
    'https://api.weather.gov/gridpoints/STO/41,68/forecast', 'energy-commodity', ['California', 'power', 'solar', 'cooling-demand'], ['earth.caiso-demand-net-demand', 'earth.wri-power-plants'], color='#f97316',
))
NEWS_AND_TRADING_SOURCES.append(nws_weather_source(
    'earth.nws-florida-citrus-weather', 'Florida Citrus Weather Forecast',
    'National Weather Service seven-day forecast for Florida citrus production with freeze, hurricane, heat, precipitation, crop damage and juice/soft-commodity correlations.', 'Florida citrus production hub', 28.54, -81.38,
    'https://api.weather.gov/gridpoints/MLB/26,68/forecast', 'agricultural-commodity', ['orange-juice', 'citrus', 'freeze-risk', 'crop-weather'], ['earth.nhc-active-tropical-cyclones', 'earth.usda-nass-news'], color='#fb923c',
))
NEWS_AND_TRADING_SOURCES.append(nws_weather_source(
    'earth.nws-gulf-energy-weather', 'US Gulf Energy Infrastructure Weather Forecast',
    'National Weather Service seven-day forecast for Houston/Gulf Coast energy infrastructure with hurricane, flood, heat, refinery disruption, shipping and crude-oil correlations.', 'US Gulf energy infrastructure hub', 29.76, -95.37,
    'https://api.weather.gov/gridpoints/HGX/63,95/forecast', 'energy-commodity', ['hurricanes', 'refineries', 'crude-oil', 'natural-gas'], ['earth.nhc-active-tropical-cyclones', 'earth.keylevels-wti-crude', 'earth.hormuz-oil-products-tankers'], color='#ef4444',
))
NEWS_AND_TRADING_SOURCES.append(nws_weather_source(
    'earth.nws-southeast-feed-weather', 'US Southeast Feed-Crop Weather Forecast',
    'National Weather Service seven-day forecast for the Southeast feed/poultry production region with heat, storm, precipitation and agricultural-demand correlations.', 'US Southeast feed production hub', 33.75, -84.39,
    'https://api.weather.gov/gridpoints/FFC/51,87/forecast', 'agricultural-commodity', ['corn', 'soybeans', 'poultry-feed', 'crop-weather'], ['earth.nws-iowa-corn-weather', 'earth.usda-nass-news'], color='#84cc16',
))
NEWS_AND_TRADING_SOURCES.append(nws_weather_source(
    'earth.nws-northeast-heating-weather', 'US Northeast Heating-Demand Weather Forecast',
    'National Weather Service seven-day forecast for the New York/Northeast heating-demand hub with freeze, heating-degree implications, natural-gas, power and transportation-disruption correlations.', 'New York Northeast heating-demand hub', 40.71, -74.01,
    'https://api.weather.gov/gridpoints/OKX/33,42/forecast', 'energy-commodity', ['heating-demand', 'natural-gas', 'power', 'winter-storm'], ['earth.keylevels-natural-gas', 'earth.noaa-nws-active-alerts'], color='#60a5fa',
))
NEWS_AND_TRADING_SOURCES.append(nws_weather_source(
    'earth.nws-pnw-wheat-weather', 'Pacific Northwest Wheat Weather Forecast',
    'National Weather Service seven-day forecast for Pacific Northwest wheat/river logistics with heat, freeze, precipitation, river disruption and crop-export correlations.', 'Pacific Northwest wheat and river logistics hub', 45.52, -122.68,
    'https://api.weather.gov/gridpoints/PQR/113,104/forecast', 'agricultural-commodity', ['wheat', 'crop-weather', 'river-logistics', 'exports'], ['earth.keylevels-wheat', 'earth.usda-nass-news'], color='#facc15',
))

def metno_weather_source(id_, name, description, anchor_label, latitude, longitude, asset_class,
                         keywords, related_layers, color="#38bdf8"):
    url=(f"https://api.met.no/weatherapi/locationforecast/2.0/compact?lat={latitude}&lon={longitude}")
    return contextualize(
        manifest(id_, name, description, "economic", url, "metno-weather", 3600000, color, 28,
                 headers={"user-agent":"worldwideview-rust/0.343 github.com/Thpow/worldwideview-rust","accept":"application/json"},
                 homepage="https://www.met.no/en/free-meteorological-data", license_name="MET Norway free meteorological data; attribution required"),
        anchor_label, latitude, longitude, "global-commodity-weather", asset_class, keywords, related_layers,
    )

NEWS_AND_TRADING_SOURCES.append(metno_weather_source(
    'earth.metno-brazil-soy-weather', 'Brazil Soy Belt Weather Forecast',
    'MET Norway high-frequency weather forecast for the Mato Grosso soy belt with heat, precipitation, crop stress, export logistics and soybean/corn correlations.', 'Brazil Mato Grosso soy belt', -12.5, -55.7, 'agricultural-commodity',
    ['soybeans', 'corn', 'Brazil', 'crop-weather'], ['earth.cftc-combined-soybeans-positioning', 'earth.nws-iowa-corn-weather'], color='#84cc16',
))
NEWS_AND_TRADING_SOURCES.append(metno_weather_source(
    'earth.metno-argentina-pampas-weather', 'Argentina Pampas Crop Weather Forecast',
    'MET Norway forecast for the Argentine Pampas crop belt with heat, rainfall, drought/flood crop stress and wheat/corn/soy export correlations.', 'Argentina Pampas crop belt', -34.6, -58.4, 'agricultural-commodity',
    ['wheat', 'corn', 'soybeans', 'Argentina'], ['earth.cftc-combined-wheat-positioning', 'earth.cftc-combined-corn-positioning'], color='#facc15',
))
NEWS_AND_TRADING_SOURCES.append(metno_weather_source(
    'earth.metno-ukraine-wheat-weather', 'Ukraine Wheat Weather Forecast',
    'MET Norway forecast for Ukraine wheat production with freeze, heat, precipitation, export logistics and Black Sea supply-risk correlations.', 'Ukraine wheat production hub', 50.45, 30.52, 'agricultural-commodity',
    ['wheat', 'Ukraine', 'Black-Sea', 'crop-weather'], ['earth.keylevels-wheat', 'earth.google-news-russia-ukraine-war'], color='#facc15',
))
NEWS_AND_TRADING_SOURCES.append(metno_weather_source(
    'earth.metno-russia-wheat-weather', 'Russia Wheat Weather Forecast',
    'MET Norway forecast for Krasnodar/Russian wheat production with freeze, heat, precipitation, export logistics and Black Sea supply correlations.', 'Russia Krasnodar wheat hub', 45.03, 38.98, 'agricultural-commodity',
    ['wheat', 'Russia', 'Black-Sea', 'crop-weather'], ['earth.keylevels-wheat', 'earth.cftc-wheat-positioning'], color='#facc15',
))
NEWS_AND_TRADING_SOURCES.append(metno_weather_source(
    'earth.metno-india-monsoon-weather', 'India Monsoon Crop Weather Forecast',
    'MET Norway forecast for Maharashtra/India monsoon crop production with extreme heat, rainfall, flood/drought, rice/cotton/sugar and energy-demand correlations.', 'India Maharashtra crop hub', 19.75, 75.71, 'agricultural-commodity',
    ['monsoon', 'India', 'rice', 'cotton', 'sugar'], ['earth.timesofindia-business-news', 'earth.noaa-planetary-k-index'], color='#fb923c',
))
NEWS_AND_TRADING_SOURCES.append(metno_weather_source(
    'earth.metno-china-grain-weather', 'China Grain Belt Weather Forecast',
    'MET Norway forecast for Henan/China grain production with heat, rainfall, flood/drought, wheat/corn output and import-demand correlations.', 'China Henan grain production hub', 34.75, 113.62, 'agricultural-commodity',
    ['China', 'wheat', 'corn', 'crop-weather'], ['earth.cftc-corn-positioning', 'earth.cftc-wheat-positioning'], color='#facc15',
))
NEWS_AND_TRADING_SOURCES.append(metno_weather_source(
    'earth.metno-australia-wheat-weather', 'Australia Wheat Weather Forecast',
    'MET Norway forecast for Western Australia wheat production/export regions with heat, rainfall, harvest logistics and global wheat correlations.', 'Western Australia wheat export hub', -31.95, 115.86, 'agricultural-commodity',
    ['wheat', 'Australia', 'exports', 'crop-weather'], ['earth.keylevels-wheat', 'earth.smh-australia-business'], color='#facc15',
))
NEWS_AND_TRADING_SOURCES.append(metno_weather_source(
    'earth.metno-canada-canola-weather', 'Canada Canola Weather Forecast',
    'MET Norway forecast for Saskatchewan canola/wheat production with freeze, heat, rainfall, crop stress and export correlations.', 'Saskatchewan canola production hub', 52.13, -106.67, 'agricultural-commodity',
    ['canola', 'wheat', 'Canada', 'crop-weather'], ['earth.keylevels-wheat', 'earth.cbc-canada-business'], color='#84cc16',
))
NEWS_AND_TRADING_SOURCES.append(metno_weather_source(
    'earth.metno-france-wheat-weather', 'France Wheat Weather Forecast',
    'MET Norway forecast for France/EU wheat production with heat, rainfall, crop stress, export competitiveness and European grain correlations.', 'France EU wheat production hub', 48.85, 2.35, 'agricultural-commodity',
    ['wheat', 'Europe', 'France', 'crop-weather'], ['earth.keylevels-wheat', 'earth.france24-business-news'], color='#facc15',
))
NEWS_AND_TRADING_SOURCES.append(metno_weather_source(
    'earth.metno-uk-power-weather', 'UK Power and Gas Demand Weather Forecast',
    'MET Norway forecast for the UK power/gas demand center with heating/cooling demand, wind, storm disruption, gas and electricity correlations.', 'UK power and gas demand hub', 51.5, -0.12, 'energy-commodity',
    ['UK', 'power', 'natural-gas', 'heating-demand'], ['earth.elexon-gb-system-prices', 'earth.elexon-gb-generation-mix'], color='#60a5fa',
))
NEWS_AND_TRADING_SOURCES.append(metno_weather_source(
    'earth.metno-germany-power-weather', 'Germany Power-Demand Weather Forecast',
    'MET Norway forecast for Germany power demand and renewable generation conditions with heating/cooling demand, wind, solar/cloud cover and electricity correlations.', 'Germany power-demand hub', 52.52, 13.4, 'energy-commodity',
    ['Germany', 'power', 'renewables', 'heating-demand'], ['earth.elexon-gb-system-prices', 'earth.wri-power-plants'], color='#60a5fa',
))
NEWS_AND_TRADING_SOURCES.append(metno_weather_source(
    'earth.metno-japan-energy-weather', 'Japan Energy-Demand Weather Forecast',
    'MET Norway forecast for Japan power/LNG demand with heating/cooling demand, storm disruption, LNG imports and electricity correlations.', 'Tokyo Japan power and LNG demand hub', 35.68, 139.65, 'energy-commodity',
    ['Japan', 'LNG', 'power', 'cooling-demand'], ['earth.keylevels-dollar-yen', 'earth.fsa-japan-en-news'], color='#fb923c',
))
NEWS_AND_TRADING_SOURCES.append(metno_weather_source(
    'earth.metno-southafrica-maize-weather', 'South Africa Maize Weather Forecast',
    'MET Norway forecast for South Africa maize production with heat, rainfall, drought/flood crop stress, food inflation and regional export correlations.', 'South Africa maize production hub', -26.2, 28.0, 'agricultural-commodity',
    ['maize', 'corn', 'South-Africa', 'crop-weather'], ['earth.cftc-corn-positioning', 'earth.moneyweb-southafrica-markets'], color='#84cc16',
))
NEWS_AND_TRADING_SOURCES.append(metno_weather_source(
    'earth.metno-qatar-lng-weather', 'Qatar LNG Export Weather Forecast',
    'MET Norway forecast for Ras Laffan/Qatar LNG export infrastructure with extreme heat, storm disruption, shipping, gas and global LNG correlations.', 'Qatar Ras Laffan LNG export hub', 25.92, 51.61, 'energy-commodity',
    ['LNG', 'Qatar', 'gas-exports', 'shipping'], ['earth.keylevels-natural-gas', 'earth.bab-el-mandeb-live-ships'], color='#f97316',
))
NEWS_AND_TRADING_SOURCES.append(metno_weather_source(
    'earth.metno-uae-energy-weather', 'UAE Energy and Power Weather Forecast',
    'MET Norway forecast for UAE power demand, energy infrastructure and Gulf export logistics with extreme heat, cooling demand, storm and crude correlations.', 'UAE energy and power hub', 25.2, 55.27, 'energy-commodity',
    ['UAE', 'power', 'crude-oil', 'cooling-demand'], ['earth.keylevels-wti-crude', 'earth.hormuz-crude-oil-tankers'], color='#f97316',
))
NEWS_AND_TRADING_SOURCES.append(metno_weather_source(
    'earth.metno-saudi-energy-weather', 'Saudi Energy Infrastructure Weather Forecast',
    'MET Norway forecast for Saudi Arabia energy demand and infrastructure with extreme heat, cooling demand, dust/storm disruption, crude and gas correlations.', 'Saudi Arabia energy infrastructure hub', 24.71, 46.68, 'energy-commodity',
    ['Saudi-Arabia', 'crude-oil', 'power', 'cooling-demand'], ['earth.inventory-saudi-crude', 'earth.keylevels-wti-crude'], color='#f97316',
))
NEWS_AND_TRADING_SOURCES.append(metno_weather_source(
    'earth.metno-egypt-power-weather', 'Egypt Power and Gas Weather Forecast',
    'MET Norway forecast for Egypt power/gas demand and Suez logistics with heat, cooling demand, storm disruption and regional energy correlations.', 'Egypt power gas and Suez logistics hub', 30.04, 31.24, 'energy-commodity',
    ['Egypt', 'natural-gas', 'power', 'Suez'], ['earth.dailynewsegypt-business', 'earth.keylevels-natural-gas'], color='#60a5fa',
))
NEWS_AND_TRADING_SOURCES.append(metno_weather_source(
    'earth.metno-norway-power-weather', 'Norway Power Weather Forecast',
    'MET Norway forecast for Norway hydropower and electricity demand with precipitation, temperature, reservoir implications, wind and Nordic power correlations.', 'Norway hydropower demand hub', 59.91, 10.75, 'energy-commodity',
    ['Norway', 'hydropower', 'Nordic-power', 'precipitation'], ['earth.elexon-gb-system-prices', 'earth.wri-power-plants'], color='#60a5fa',
))
NEWS_AND_TRADING_SOURCES.append(metno_weather_source(
    'earth.metno-sweden-power-weather', 'Sweden Power Weather Forecast',
    'MET Norway forecast for Sweden electricity demand and Nordic generation conditions with heating demand, wind, precipitation and power-price correlations.', 'Sweden Nordic power hub', 59.33, 18.07, 'energy-commodity',
    ['Sweden', 'Nordic-power', 'wind', 'heating-demand'], ['earth.elexon-gb-system-prices', 'earth.wri-power-plants'], color='#60a5fa',
))
NEWS_AND_TRADING_SOURCES.append(metno_weather_source(
    'earth.metno-spain-solar-weather', 'Spain Solar and Power Weather Forecast',
    'MET Norway forecast for Spain solar/power generation and demand with heat, cloud cover, wind, cooling demand and Iberian power correlations.', 'Spain solar power hub', 40.42, -3.7, 'energy-commodity',
    ['Spain', 'solar', 'power', 'cooling-demand'], ['earth.elexon-gb-system-prices', 'earth.wri-power-plants'], color='#facc15',
))
NEWS_AND_TRADING_SOURCES.append(metno_weather_source(
    'earth.metno-italy-power-weather', 'Italy Power and Gas Weather Forecast',
    'MET Norway forecast for Italy power/gas demand with heating/cooling demand, storm disruption, LNG imports and European energy correlations.', 'Italy power and gas demand hub', 45.46, 9.19, 'energy-commodity',
    ['Italy', 'power', 'natural-gas', 'LNG'], ['earth.keylevels-natural-gas', 'earth.elexon-gb-system-prices'], color='#60a5fa',
))
NEWS_AND_TRADING_SOURCES.append(metno_weather_source(
    'earth.metno-turkey-energy-weather', 'Turkey Energy and Bosphorus Weather Forecast',
    'MET Norway forecast for Turkey energy demand and Bosphorus logistics with heat, winter demand, storm disruption, gas and shipping correlations.', 'Turkey energy and Bosphorus logistics hub', 41.01, 28.98, 'energy-commodity',
    ['Turkey', 'natural-gas', 'power', 'Bosphorus'], ['earth.keylevels-natural-gas', 'earth.bab-el-mandeb-live-ships'], color='#f97316',
))
NEWS_AND_TRADING_SOURCES.append(metno_weather_source(
    'earth.metno-korea-energy-weather', 'South Korea Power and LNG Weather Forecast',
    'MET Norway forecast for South Korea power/LNG demand with heating/cooling demand, typhoon disruption, LNG imports and manufacturing-energy correlations.', 'South Korea power and LNG demand hub', 37.57, 126.98, 'energy-commodity',
    ['South-Korea', 'LNG', 'power', 'manufacturing'], ['earth.inventory-south-korea-crude', 'earth.korea-herald-business-news'], color='#fb923c',
))
NEWS_AND_TRADING_SOURCES.append(metno_weather_source(
    'earth.metno-china-power-weather', 'China Power-Demand Weather Forecast',
    'MET Norway forecast for Beijing/China power and industrial energy demand with heat, cold, storm disruption, coal/gas/power and manufacturing correlations.', 'China Beijing power-demand hub', 39.9, 116.41, 'energy-commodity',
    ['China', 'power', 'coal', 'natural-gas'], ['earth.metno-china-grain-weather', 'earth.keylevels-china-fxi'], color='#ef4444',
))
NEWS_AND_TRADING_SOURCES.append(metno_weather_source(
    'earth.metno-vietnam-rice-weather', 'Vietnam Mekong Rice Weather Forecast',
    'MET Norway forecast for Vietnam Mekong rice production/export regions with monsoon rainfall, flood/drought, heat and global rice correlations.', 'Vietnam Mekong rice export hub', 10.03, 105.78, 'agricultural-commodity',
    ['rice', 'Vietnam', 'monsoon', 'exports'], ['earth.cftc-rough-rice-positioning', 'earth.vnexpress-vietnam-business'], color='#84cc16',
))
NEWS_AND_TRADING_SOURCES.append(metno_weather_source(
    'earth.metno-thailand-rice-weather', 'Thailand Rice Weather Forecast',
    'MET Norway forecast for Thailand rice production with monsoon rainfall, heat, flood/drought, export logistics and global rice correlations.', 'Thailand rice production hub', 13.76, 100.5, 'agricultural-commodity',
    ['rice', 'Thailand', 'monsoon', 'exports'], ['earth.cftc-rough-rice-positioning', 'earth.bangkokpost-thailand-business'], color='#84cc16',
))
NEWS_AND_TRADING_SOURCES.append(metno_weather_source(
    'earth.metno-indonesia-palm-weather', 'Indonesia Palm Oil Weather Forecast',
    'MET Norway forecast for Sumatra/Indonesia palm-oil production with rainfall, heat, drought/flood stress, export logistics and vegetable-oil correlations.', 'Indonesia Sumatra palm-oil hub', 0.51, 101.45, 'agricultural-commodity',
    ['palm-oil', 'Indonesia', 'vegetable-oils', 'exports'], ['earth.cftc-soybean-oil-positioning', 'earth.keylevels-soybeanoil'], color='#84cc16',
))
NEWS_AND_TRADING_SOURCES.append(metno_weather_source(
    'earth.metno-malaysia-palm-weather', 'Malaysia Palm Oil Weather Forecast',
    'MET Norway forecast for Malaysia palm-oil production/export regions with rainfall, heat, drought/flood stress, logistics and vegetable-oil correlations.', 'Malaysia palm-oil export hub', 3.14, 101.7, 'agricultural-commodity',
    ['palm-oil', 'Malaysia', 'vegetable-oils', 'exports'], ['earth.cftc-soybean-oil-positioning', 'earth.fmt-malaysia-business'], color='#84cc16',
))
NEWS_AND_TRADING_SOURCES.append(metno_weather_source(
    'earth.metno-chile-copper-weather', 'Chile Copper Mining Weather Forecast',
    'MET Norway forecast for Chile copper-mining regions with heat, precipitation, water stress, power demand, mine disruption and copper correlations.', 'Chile copper mining hub', -33.45, -70.66, 'metals-commodity',
    ['copper', 'Chile', 'mining', 'water-risk'], ['earth.keylevels-copper', 'earth.cftc-copper-positioning'], color='#fb923c',
))
NEWS_AND_TRADING_SOURCES.append(metno_weather_source(
    'earth.metno-peru-copper-weather', 'Peru Copper Mining Weather Forecast',
    'MET Norway forecast for Peru copper-mining regions with precipitation, heat, flood/landslide disruption, power demand and copper correlations.', 'Peru copper mining hub', -16.4, -71.54, 'metals-commodity',
    ['copper', 'Peru', 'mining', 'landslide-risk'], ['earth.keylevels-copper', 'earth.cftc-copper-positioning'], color='#fb923c',
))
NEWS_AND_TRADING_SOURCES.append(metno_weather_source(
    'earth.metno-mexico-energy-weather', 'Mexico Energy and Crop Weather Forecast',
    'MET Norway forecast for Mexico power demand and crop production with heat, rainfall, drought/flood stress, energy demand and agricultural correlations.', 'Mexico energy and crop hub', 19.43, -99.13, 'energy-commodity',
    ['Mexico', 'power', 'corn', 'energy-demand'], ['earth.elfinanciero-mexico-markets', 'earth.kalshi-newmexico-crude-markets'], color='#f97316',
))
NEWS_AND_TRADING_SOURCES.append(metno_weather_source(
    'earth.metno-morocco-wheat-weather', 'Morocco Wheat and Phosphate Weather Forecast',
    'MET Norway forecast for Morocco wheat/phosphate production with heat, rainfall, drought stress, food inflation and fertilizer/mining correlations.', 'Morocco wheat and phosphate hub', 33.57, -7.59, 'agricultural-commodity',
    ['wheat', 'Morocco', 'phosphate', 'drought'], ['earth.keylevels-wheat', 'earth.cftc-wheat-positioning'], color='#facc15',
))
NEWS_AND_TRADING_SOURCES.append(metno_weather_source(
    'earth.metno-bangladesh-rice-weather', 'Bangladesh Rice Monsoon Weather Forecast',
    'MET Norway forecast for Bangladesh rice production with monsoon rainfall, flooding, heat, food-security and global rice correlations.', 'Bangladesh rice production hub', 23.81, 90.41, 'agricultural-commodity',
    ['rice', 'Bangladesh', 'monsoon', 'food-security'], ['earth.cftc-rough-rice-positioning', 'earth.reliefweb-humanitarian-updates'], color='#84cc16',
))
NEWS_AND_TRADING_SOURCES.append(rss_news_source(
    'earth.reinsurance-news-market', 'Reinsurance News Market Coverage',
    'Reinsurance and insurance-linked securities market news covering catastrophe risk, pricing, capital flows, losses, and trading-relevant insurance correlations.', 'https://www.reinsurancene.ws/feed/', 'economic', 'Bermuda reinsurance market', 32.294, -64.783,
    'insurance-markets', 'insurance-risk', ['reinsurance', 'ILS', 'catastrophe-risk', 'insurance'], ['earth.kalshi-hurricane-risk-markets', 'earth.nhc-active-tropical-cyclones'], color='#38bdf8',
))
NEWS_AND_TRADING_SOURCES.append(rss_news_source(
    'earth.artemis-catastrophe-insurance-news', 'Artemis Catastrophe Bond and ILS News',
    'Artemis catastrophe bond, insurance-linked securities, reinsurance and risk-transfer news correlated with hurricanes, earthquakes, disaster losses and alternative-capital markets.', 'https://www.artemis.bm/feed/', 'economic', 'Bermuda insurance-linked securities market', 32.294, -64.783,
    'insurance-linked-securities', 'insurance-risk', ['catastrophe-bonds', 'ILS', 'reinsurance', 'disaster-risk'], ['earth.kalshi-hurricane-risk-markets', 'earth.usgs-significant-earthquakes-week'], color='#38bdf8',
))
NEWS_AND_TRADING_SOURCES.append(rss_news_source(
    'earth.insurancejournal-us-market-news', 'Insurance Journal US Market News',
    'US insurance market news covering catastrophe losses, casualty/property pricing, litigation, regulation, and insurance-sector trading correlations.', 'https://www.insurancejournal.com/feed/', 'economic', 'New York insurance market', 40.706, -74.011,
    'insurance-markets', 'insurance-risk', ['insurance', 'underwriting', 'catastrophe-losses', 'regulation'], ['earth.nhc-active-tropical-cyclones', 'earth.usgs-significant-earthquakes-week'], color='#60a5fa',
))
NEWS_AND_TRADING_SOURCES.append(rss_news_source(
    'earth.marinelink-shipping-news', 'MarineLink Maritime and Shipping News',
    'MarineLink maritime, offshore, shipping, shipbuilding, port and marine-engineering news correlated with global trade, energy logistics and chokepoint risk.', 'https://www.marinelink.com/rss', 'economic', 'New York maritime media center', 40.706, -74.011,
    'maritime-logistics', 'shipping', ['shipping', 'shipbuilding', 'ports', 'offshore'], ['earth.hormuz-strait-live-traffic', 'earth.digitraffic-ais-vessels'], color='#22d3ee',
))
NEWS_AND_TRADING_SOURCES.append(rss_news_source(
    'earth.powertechnology-power-news', 'Power Technology Global Power News',
    'Power Technology generation, grid, nuclear, renewables, power-market and utility-infrastructure news correlated with energy prices, weather and power-demand layers.', 'https://www.power-technology.com/feed/', 'economic', 'London energy media center', 51.507, -0.128,
    'power-infrastructure', 'energy-commodity', ['power', 'utilities', 'nuclear', 'renewables'], ['earth.wri-power-plants', 'earth.elexon-gb-system-prices'], color='#f97316',
))
NEWS_AND_TRADING_SOURCES.append(rss_news_source(
    'earth.naturalgasintel-market-news', 'Natural Gas Intelligence Market News',
    'Natural Gas Intelligence North American gas market, pipeline, LNG, storage, basis and power-demand news correlated with Henry Hub key levels and weather-driven energy trading.', 'https://www.naturalgasintel.com/feed/', 'economic', 'Houston natural gas market', 29.76, -95.369,
    'natural-gas-markets', 'energy-commodity', ['natural-gas', 'LNG', 'pipelines', 'Henry-Hub'], ['earth.keylevels-natural-gas', 'earth.eia-weekly-natural-gas-storage'], color='#f97316',
))
NEWS_AND_TRADING_SOURCES.append(rss_news_source(
    'earth.farmprogress-us-crop-news', 'Farm Progress US Crop News',
    'Farm Progress US crop, weather, grain-market, input-cost and farm-policy news correlated with corn, wheat, soybean positioning and US crop-weather forecasts.', 'https://www.farmprogress.com/rss.xml', 'economic', 'US Midwest agricultural center', 41.586, -93.625,
    'agricultural-markets', 'agricultural-commodity', ['corn', 'soybeans', 'wheat', 'farm-policy'], ['earth.keylevels-corn', 'earth.nws-iowa-corn-weather'], color='#84cc16',
))
NEWS_AND_TRADING_SOURCES.append(rss_news_source(
    'earth.agriland-ireland-agriculture-news', 'Agriland Ireland Agriculture News',
    'Irish and European agriculture news covering dairy, livestock, crops, farm inputs, weather and food-production correlations.', 'https://www.agriland.ie/feed/', 'economic', 'Dublin agricultural media center', 53.349, -6.26,
    'european-agriculture', 'agricultural-commodity', ['Ireland', 'agriculture', 'dairy', 'livestock'], ['earth.keylevels-wheat', 'earth.metno-france-wheat-weather'], color='#84cc16',
))
NEWS_AND_TRADING_SOURCES.append(rss_news_source(
    'earth.theloadstar-logistics-news', 'The Loadstar Logistics News',
    'The Loadstar freight, container shipping, air cargo, forwarding, supply-chain and logistics-market news correlated with ports, vessels, cargo aviation and global trade.', 'https://theloadstar.com/feed/', 'economic', 'London logistics media center', 51.507, -0.128,
    'logistics-markets', 'shipping', ['container-shipping', 'air-cargo', 'freight', 'supply-chain'], ['earth.freightwaves-logistics-news', 'earth.hormuz-strait-live-traffic'], color='#22d3ee',
))
NEWS_AND_TRADING_SOURCES.append(rss_news_source(
    'earth.logisticsmanager-freight-news', 'Logistics Manager Freight News',
    'Logistics Manager supply-chain, warehousing, freight, transport and distribution news correlated with logistics volumes, shipping disruption and industrial demand.', 'https://www.logisticsmanager.com/feed/', 'economic', 'London logistics media center', 51.507, -0.128,
    'logistics-markets', 'shipping', ['logistics', 'warehousing', 'freight', 'distribution'], ['earth.theloadstar-logistics-news', 'earth.freightwaves-logistics-news'], color='#22d3ee',
))
NEWS_AND_TRADING_SOURCES.append(rss_news_source(
    'earth.aerotime-aviation-news', 'AeroTime Aviation News',
    'AeroTime airline, aircraft, airport, aerospace and aviation-market news correlated with cargo-aircraft traffic, airport disruptions, defense aerospace and travel demand.', 'https://www.aerotime.aero/feed', 'economic', 'London aviation media center', 51.507, -0.128,
    'aviation-markets', 'industrial-equity', ['airlines', 'airports', 'aerospace', 'aviation'], ['earth.aviationweek-aerospace-news', 'earth.flightglobal-aviation-news'], color='#60a5fa',
))
NEWS_AND_TRADING_SOURCES.append(rss_news_source(
    'earth.aviation24-airline-news', 'Aviation24 Airline News',
    'Aviation24 airline, airport, aircraft and route-development news correlated with passenger demand, cargo aviation, airport disruption and aerospace supply chains.', 'https://www.aviation24.be/feed/', 'economic', 'Brussels aviation media center', 50.85, 4.352,
    'aviation-markets', 'industrial-equity', ['airlines', 'airports', 'routes', 'aviation'], ['earth.aerotime-aviation-news', 'earth.flightglobal-aviation-news'], color='#60a5fa',
))
NEWS_AND_TRADING_SOURCES.append(rss_news_source(
    'earth.aircargoweek-cargo-news', 'Air Cargo Week News',
    'Air Cargo Week freight aviation, airport cargo, logistics, capacity and supply-chain news correlated with cargo-aircraft traffic and global trade.', 'https://www.aircargoweek.com/feed/', 'economic', 'London air-cargo media center', 51.507, -0.128,
    'air-cargo-logistics', 'shipping', ['air-cargo', 'freight', 'airports', 'supply-chain'], ['earth.aircargonews-cargo-news', 'earth.theloadstar-logistics-news'], color='#22d3ee',
))
NEWS_AND_TRADING_SOURCES.append(rss_news_source(
    'earth.stattimes-aircargo-news', 'STAT Times Air Cargo News',
    'STAT Times air cargo, aviation logistics, freight forwarding, airport cargo and supply-chain news correlated with cargo aviation and global trade.', 'https://www.stattimes.com/feed/', 'economic', 'Mumbai air-cargo media center', 19.076, 72.877,
    'air-cargo-logistics', 'shipping', ['air-cargo', 'freight-forwarding', 'logistics', 'aviation'], ['earth.aircargoweek-cargo-news', 'earth.theloadstar-logistics-news'], color='#22d3ee',
))
NEWS_AND_TRADING_SOURCES.append(rss_news_source(
    'earth.globalrailnews-rail-news', 'Global Rail News',
    'Global Rail News passenger/freight rail, infrastructure, rolling-stock and rail-policy coverage correlated with logistics, industrial demand and transportation disruption.', 'https://www.globalrailnews.com/feed/', 'economic', 'London rail media center', 51.507, -0.128,
    'rail-logistics', 'industrial-equity', ['rail', 'freight', 'infrastructure', 'transport'], ['earth.freightwaves-logistics-news', 'earth.theloadstar-logistics-news'], color='#a3e635',
))
NEWS_AND_TRADING_SOURCES.append(rss_news_source(
    'earth.energystorage-news', 'Energy Storage News',
    'Energy-storage.news battery storage, grid flexibility, renewable integration, utility-scale storage and power-market infrastructure news correlated with power prices and energy transition.', 'https://www.energy-storage.news/feed/', 'economic', 'London energy media center', 51.507, -0.128,
    'energy-storage', 'energy-commodity', ['batteries', 'energy-storage', 'grid', 'renewables'], ['earth.wri-power-plants', 'earth.metno-germany-power-weather'], color='#f97316',
))
NEWS_AND_TRADING_SOURCES.append(rss_news_source(
    'earth.immining-mining-news', 'International Mining News',
    'International Mining underground/surface mining technology, equipment, automation, safety and project news correlated with metals production and mining supply chains.', 'https://im-mining.com/feed/', 'economic', 'London mining media center', 51.507, -0.128,
    'mining-operations', 'metals-commodity', ['mining', 'equipment', 'automation', 'metals'], ['earth.miningcom-global-news', 'earth.keylevels-copper'], color='#fb923c',
))
NEWS_AND_TRADING_SOURCES.append(rss_news_source(
    'earth.miningtechnology-mining-news', 'Mining Technology News',
    'Mining Technology project, commodity, equipment, regulation and mine-operations news correlated with metals, critical minerals and mining-equity risk.', 'https://www.mining-technology.com/feed/', 'economic', 'London mining media center', 51.507, -0.128,
    'mining-markets', 'metals-commodity', ['mining', 'critical-minerals', 'metals', 'projects'], ['earth.miningcom-global-news', 'earth.keylevels-copper'], color='#fb923c',
))
NEWS_AND_TRADING_SOURCES.append(rss_news_source(
    'earth.utilitydive-power-news', 'Utility Dive Power Market News',
    'Utility Dive utility regulation, grid reliability, power markets, renewables, transmission and electricity-policy news correlated with power prices, weather and infrastructure.', 'https://www.utilitydive.com/feeds/news/', 'economic', 'Washington energy policy center', 38.895, -77.036,
    'power-markets', 'energy-commodity', ['utilities', 'power-markets', 'grid', 'renewables'], ['earth.wri-power-plants', 'earth.elexon-gb-system-prices'], color='#f97316',
))
NEWS_AND_TRADING_SOURCES.append(rss_news_source(
    'earth.constructiondive-construction-news', 'Construction Dive News',
    'US construction, infrastructure, labor, materials, project and contractor news correlated with housing, industrial equities, commodities and public spending.', 'https://www.constructiondive.com/feeds/news/', 'economic', 'Washington construction policy center', 38.895, -77.036,
    'construction-industrial', 'industrial-equity', ['construction', 'infrastructure', 'materials', 'housing'], ['earth.fred-houst', 'earth.keylevels-industrials-xli'], color='#a3e635',
))
NEWS_AND_TRADING_SOURCES.append(rss_news_source(
    'earth.manufacturingdive-industrial-news', 'Manufacturing Dive News',
    'US manufacturing, factory investment, supply-chain, automation, labor and industrial-policy news correlated with production, sector ETFs and logistics.', 'https://www.manufacturingdive.com/feeds/news/', 'economic', 'Washington manufacturing policy center', 38.895, -77.036,
    'manufacturing-industrial', 'industrial-equity', ['manufacturing', 'factories', 'supply-chain', 'automation'], ['earth.fred-indpro', 'earth.options-industrials-xli'], color='#a3e635',
))
NEWS_AND_TRADING_SOURCES.append(rss_news_source(
    'earth.retaildive-consumer-news', 'Retail Dive Consumer News',
    'US retail, e-commerce, consumer-demand, inventory, pricing and supply-chain news correlated with consumption, retail earnings and consumer-discretionary positioning.', 'https://www.retaildive.com/feeds/news/', 'economic', 'New York retail market', 40.706, -74.011,
    'consumer-retail', 'consumer-equity', ['retail', 'e-commerce', 'consumer-demand', 'inventories'], ['earth.fred-rsafs', 'earth.options-discretionary-xly'], color='#f472b6',
))
NEWS_AND_TRADING_SOURCES.append(rss_news_source(
    'earth.fooddive-food-news', 'Food Dive Food Industry News',
    'US food manufacturing, grocery, input-cost, supply-chain, agriculture and consumer-staples news correlated with crop prices, inflation and consumer staples.', 'https://www.fooddive.com/feeds/news/', 'economic', 'New York food industry center', 40.706, -74.011,
    'food-consumer', 'consumer-equity', ['food', 'groceries', 'agriculture', 'consumer-staples'], ['earth.fred-rsafs', 'earth.keylevels-corn'], color='#84cc16',
))
NEWS_AND_TRADING_SOURCES.append(rss_news_source(
    'earth.biopharmadive-biotech-news', 'BioPharma Dive News',
    'Biotech and pharmaceutical trial, approval, regulation, manufacturing and market news correlated with XBI/XLV positioning, FDA catalysts and healthcare volatility.', 'https://www.biopharmadive.com/feeds/news/', 'economic', 'Washington pharmaceutical policy center', 38.895, -77.036,
    'biotech-pharma', 'healthcare-equity', ['biotech', 'pharma', 'FDA', 'drug-approvals'], ['earth.options-biotech-xbi', 'earth.options-healthcare-xlv'], color='#22d3ee',
))
NEWS_AND_TRADING_SOURCES.append(rss_news_source(
    'earth.pharmatech-pharma-news', 'Pharmaceutical Technology News',
    'Pharmaceutical Technology drug-development, manufacturing, regulation, trials and pharma-supply-chain news correlated with healthcare equities and FDA catalysts.', 'https://www.pharmaceutical-technology.com/feed/', 'economic', 'London pharmaceutical media center', 51.507, -0.128,
    'pharma-manufacturing', 'healthcare-equity', ['pharmaceuticals', 'drug-development', 'manufacturing', 'regulation'], ['earth.biopharmadive-biotech-news', 'earth.options-healthcare-xlv'], color='#22d3ee',
))
NEWS_AND_TRADING_SOURCES.append(rss_news_source(
    'earth.semiconductordigest-news', 'Semiconductor Digest News',
    'Semiconductor Digest fabrication, packaging, equipment, materials and chip-supply-chain news correlated with semiconductor ETFs, Taiwan/Asia manufacturing and AI infrastructure.', 'https://www.semiconductor-digest.com/feed/', 'economic', 'Arizona semiconductor manufacturing hub', 33.448, -112.074,
    'semiconductor-supply-chain', 'technology-equity', ['semiconductors', 'fabs', 'chip-equipment', 'supply-chain'], ['earth.options-semiconductor-smh', 'earth.google-news-semiconductor-technology'], color='#a3e635',
))
NEWS_AND_TRADING_SOURCES.append(rss_news_source(
    'earth.eenewseurope-electronics-news', 'eeNews Europe Electronics News',
    'European electronics, semiconductor, embedded-systems, power-electronics and chip-supply-chain news correlated with semiconductor manufacturing and industrial technology.', 'https://www.eenewseurope.com/en/feed/', 'economic', 'Brussels electronics media center', 50.85, 4.352,
    'semiconductor-electronics', 'technology-equity', ['semiconductors', 'electronics', 'Europe', 'power-electronics'], ['earth.semiconductordigest-news', 'earth.options-semiconductor-soxx'], color='#a3e635',
))

NOAA_FLOOD_REVIEW_THRESHOLDS_MLLW = {
    "8518750": 7.2, "9410660": 6.99, "8771450": 4.0, "8761724": 2.47,
    "8723214": 3.55, "8670870": 9.5, "8638610": 4.5, "8574680": 3.39,
    "8443970": 12.5, "9447130": 13.46, "1612340": 2.6, "8665530": 7.01,
    "8720218": 6.75, "8721604": 5.69, "8726607": 5.18, "8737048": 3.35,
    "8760922": 2.85, "8775237": 2.63, "8772471": 3.88, "8770822": 3.93,
    "8767816": 3.04, "8545240": 8.2, "8465705": 8.62, "8454000": 7.0,
    "8418150": 12.0, "8658120": 5.5, "9414290": 7.04, "9414750": 8.5,
    "9414523": 10.16, "9415144": 6.75, "9410170": 7.53, "9446484": 14.07,
    "9440083": 14.22, "9455920": 34.88, "9452210": 23.51, "1615680": 3.06,
    "1617760": 3.3,
}

def noaa_coops_source(id_, name, description, station, anchor_label, latitude, longitude,
                      keywords, related_layers, color="#22d3ee", dataset_kind="water-level", product="water_level"):
    url=(f"https://api.tidesandcurrents.noaa.gov/api/prod/datagetter?product={product}&date=latest&"
         f"station={station}&time_zone=gmt&units=english&format=json" + ("&datum=MLLW" if product == "water_level" else ""))
    source=contextualize(
        manifest(id_,name,description,"economic",url,"noaa-coops",300000,color,10,
                 homepage="https://tidesandcurrents.noaa.gov/",license_name="NOAA public data"),
        anchor_label,latitude,longitude,"port-water-conditions","shipping",keywords,related_layers)
    source["x-wwv-source"]["datasetKind"]=dataset_kind
    if product == "water_level" and station in NOAA_FLOOD_REVIEW_THRESHOLDS_MLLW:
        source["x-wwv-source"]["floodReviewThreshold"]=NOAA_FLOOD_REVIEW_THRESHOLDS_MLLW[station]
    return source

NEWS_AND_TRADING_SOURCES.append(noaa_coops_source(
    'earth.noaa-water-newyork-battery', 'NOAA New York Harbor Water Level',
    'Live NOAA water-level observations at The Battery for New York/New Jersey port operations, coastal flooding, shipping access and infrastructure risk.', '8518750', 'New York Harbor The Battery', 40.7006, -74.0142,
    ['New-York', 'port', 'water-level', 'shipping'], ['earth.port-new-york-new-jersey-congestion', 'earth.faa-active-airport-events'],
))
NEWS_AND_TRADING_SOURCES.append(noaa_coops_source(
    'earth.noaa-water-losangeles', 'NOAA Los Angeles Port Water Level',
    'Live NOAA water-level observations at Los Angeles for San Pedro Bay port operations, coastal flooding, shipping access and logistics risk.', '9410660', 'Port of Los Angeles', 33.7199, -118.2728,
    ['Los-Angeles', 'port', 'water-level', 'shipping'], ['earth.port-la-long-beach-congestion', 'earth.los-angeles-import-values'],
))
NEWS_AND_TRADING_SOURCES.append(noaa_coops_source(
    'earth.noaa-water-galveston', 'NOAA Galveston Water Level',
    'Live NOAA water-level observations at Galveston Pier 21 for Houston/Gulf energy logistics, coastal flooding, shipping access and hurricane risk.', '8771450', 'Galveston Houston Ship Channel', 29.3108, -94.7939,
    ['Galveston', 'Houston', 'port', 'energy-logistics'], ['earth.nws-gulf-energy-weather', 'earth.keylevels-wti-crude'],
))
NEWS_AND_TRADING_SOURCES.append(noaa_coops_source(
    'earth.noaa-water-grandisle', 'NOAA Grand Isle Louisiana Water Level',
    'Live NOAA water-level observations at Grand Isle for Louisiana offshore energy, Gulf shipping, hurricane surge and coastal-infrastructure risk.', '8761724', 'Grand Isle Louisiana energy coast', 29.2634, -89.9567,
    ['Louisiana', 'offshore-energy', 'storm-surge', 'shipping'], ['earth.nws-gulf-energy-weather', 'earth.keylevels-natural-gas'],
))
NEWS_AND_TRADING_SOURCES.append(noaa_coops_source(
    'earth.noaa-water-miami', 'NOAA Miami Virginia Key Water Level',
    'Live NOAA water-level observations at Virginia Key/Miami for Florida ports, hurricane surge, coastal flooding and marine logistics risk.', '8723214', 'Miami Virginia Key port coast', 25.7314, -80.1618,
    ['Miami', 'Florida', 'storm-surge', 'ports'], ['earth.nws-florida-citrus-weather', 'earth.nhc-active-tropical-cyclones'],
))
NEWS_AND_TRADING_SOURCES.append(noaa_coops_source(
    'earth.noaa-water-savannah', 'NOAA Savannah Water Level',
    'Live NOAA water-level observations at Fort Pulaski/Savannah for container-port operations, coastal flooding, shipping access and hurricane risk.', '8670870', 'Savannah Fort Pulaski port coast', 32.0346, -80.9022,
    ['Savannah', 'container-port', 'water-level', 'shipping'], ['earth.port-savannah-congestion', 'earth.savannah-ships-awaiting-berth'],
))
NEWS_AND_TRADING_SOURCES.append(noaa_coops_source(
    'earth.noaa-water-norfolk', 'NOAA Norfolk Water Level',
    'Live NOAA water-level observations at Sewells Point/Norfolk for Virginia port operations, naval infrastructure, coastal flooding and shipping access.', '8638610', 'Norfolk Sewells Point port coast', 36.9467, -76.33,
    ['Norfolk', 'naval-infrastructure', 'port', 'water-level'], ['earth.marinelink-shipping-news', 'earth.nhc-atlantic-tropical-outlook'],
))
NEWS_AND_TRADING_SOURCES.append(noaa_coops_source(
    'earth.noaa-water-baltimore', 'NOAA Baltimore Water Level',
    'Live NOAA water-level observations at Baltimore for Chesapeake port operations, coastal flooding, shipping access and logistics risk.', '8574680', 'Baltimore Chesapeake port', 39.2667, -76.5783,
    ['Baltimore', 'Chesapeake', 'container-port', 'shipping'], ['earth.theloadstar-logistics-news', 'earth.freightwaves-logistics-news'],
))
NEWS_AND_TRADING_SOURCES.append(noaa_coops_source(
    'earth.noaa-water-boston', 'NOAA Boston Water Level',
    'Live NOAA water-level observations at Boston for New England port operations, coastal flooding, shipping access and storm risk.', '8443970', 'Boston Harbor port', 42.3539, -71.0503,
    ['Boston', 'New-England', 'port', 'water-level'], ['earth.nws-northeast-heating-weather', 'earth.marinelink-shipping-news'],
))
NEWS_AND_TRADING_SOURCES.append(noaa_coops_source(
    'earth.noaa-water-seattle', 'NOAA Seattle Water Level',
    'Live NOAA water-level observations at Seattle for Pacific Northwest port operations, coastal flooding, shipping access and export logistics.', '9447130', 'Seattle Puget Sound port', 47.6026, -122.3393,
    ['Seattle', 'Puget-Sound', 'container-port', 'shipping'], ['earth.nws-pnw-wheat-weather', 'earth.us-ships-awaiting-berth'],
))
NEWS_AND_TRADING_SOURCES.append(noaa_coops_source(
    'earth.noaa-water-honolulu', 'NOAA Honolulu Water Level',
    'Live NOAA water-level observations at Honolulu for Hawaii port operations, Pacific shipping, coastal flooding and island logistics risk.', '1612340', 'Honolulu Harbor port', 21.3061, -157.865,
    ['Hawaii', 'Honolulu', 'Pacific-shipping', 'port'], ['earth.nhc-central-pacific-tropical-outlook', 'earth.hormuz-daily-gas-exports'],
))


NOAA_PORT_ENVIRONMENT_STATIONS = [
    ("newyork", "8518750", "New York Harbor The Battery", 40.7006, -74.0142, "earth.noaa-water-newyork-battery", {"water_temperature", "air_temperature", "air_pressure"}),
    ("losangeles", "9410660", "Port of Los Angeles", 33.7199, -118.2728, "earth.noaa-water-losangeles", {"air_pressure"}),
    ("galveston", "8771450", "Galveston Houston Ship Channel", 29.3108, -94.7939, "earth.noaa-water-galveston", {"water_temperature", "air_temperature", "wind", "air_pressure"}),
    ("grandisle", "8761724", "Grand Isle Louisiana energy coast", 29.2634, -89.9567, "earth.noaa-water-grandisle", {"water_temperature", "air_temperature", "wind", "air_pressure"}),
    ("miami", "8723214", "Miami Virginia Key port coast", 25.7314, -80.1618, "earth.noaa-water-miami", {"water_temperature", "air_temperature", "wind", "air_pressure"}),
    ("savannah", "8670870", "Savannah Fort Pulaski port coast", 32.0346, -80.9022, "earth.noaa-water-savannah", {"water_temperature", "air_temperature", "wind", "air_pressure"}),
    ("norfolk", "8638610", "Norfolk Sewells Point port coast", 36.9467, -76.3300, "earth.noaa-water-norfolk", {"water_temperature", "air_temperature", "air_pressure"}),
    ("baltimore", "8574680", "Baltimore Chesapeake port", 39.2667, -76.5783, "earth.noaa-water-baltimore", {"water_temperature", "air_temperature", "wind", "air_pressure"}),
    ("boston", "8443970", "Boston Harbor port", 42.3539, -71.0503, "earth.noaa-water-boston", {"air_temperature", "air_pressure"}),
    ("seattle", "9447130", "Seattle Puget Sound port", 47.6026, -122.3393, "earth.noaa-water-seattle", {"air_pressure"}),
    ("honolulu", "1612340", "Honolulu Harbor port", 21.3061, -157.8650, "earth.noaa-water-honolulu", {"water_temperature", "air_temperature", "wind", "air_pressure"}),
]
NOAA_PORT_ENVIRONMENT_PRODUCTS = [
    ("water_temperature", "water-temperature", "Water Temperature", "water temperature affecting port biology, fog formation, storm intensity and coastal operations", "#06b6d4"),
    ("air_temperature", "air-temperature", "Air Temperature", "air temperature affecting port labor, cargo handling, energy demand and coastal operations", "#f97316"),
    ("wind", "wind", "Wind", "wind affecting vessel berthing, crane operations, port closures, aviation and coastal storm risk", "#a78bfa"),
    ("air_pressure", "air-pressure", "Air Pressure", "barometric pressure affecting marine weather, storm development and coastal operations", "#64748b"),
]
for slug, station, anchor_label, latitude, longitude, water_layer, valid_products in NOAA_PORT_ENVIRONMENT_STATIONS:
    port_name = anchor_label.split(" port", 1)[0].replace(" Harbor", "").replace(" coast", "")
    for product, dataset_kind, product_label, product_meaning, product_color in NOAA_PORT_ENVIRONMENT_PRODUCTS:
        if product not in valid_products:
            continue
        NEWS_AND_TRADING_SOURCES.append(noaa_coops_source(
            f"earth.noaa-{dataset_kind}-{slug}",
            f"NOAA {port_name} {product_label}",
            f"Live NOAA {product_label.lower()} observations at {anchor_label} for {product_meaning}, with exact station coordinates, quality flags, MSA and shipping correlations.",
            station, anchor_label, latitude, longitude,
            [dataset_kind, "port", "marine-weather", "shipping"],
            [water_layer, "earth.marinelink-shipping-news"],
            color=product_color,
            dataset_kind=dataset_kind, product=product,
        ))



NOAA_EXPANDED_PORT_STATIONS = [
    ("charleston","8665530","Charleston South Carolina port",32.780834,-79.923615,"Charleston","southeast-container-port"),
    ("jacksonville","8720218","Mayport Jacksonville port",30.398167,-81.42789,"Jacksonville","southeast-container-port"),
    ("portcanaveral","8721604","Port Canaveral Florida",28.4158,-80.5931,"Port-Canaveral","cruise-cargo-port"),
    ("tampa","8726607","Port Tampa Bay",27.8578,-82.5528,"Tampa","gulf-bulk-port"),
    ("mobile","8737048","Mobile Alabama State Docks",30.70461,-88.03961,"Mobile","gulf-container-port"),
    ("neworleans","8760922","Southwest Pass New Orleans approach",28.9322,-89.4075,"New-Orleans","river-energy-port"),
    ("portaransas","8775237","Port Aransas Corpus Christi approach",27.8397,-97.0725,"Corpus-Christi","energy-export-port"),
    ("freeport","8772471","Freeport Harbor Texas",28.9357,-95.2942,"Freeport","chemical-energy-port"),
    ("sabinepass","8770822","Texas Point Sabine Pass",29.6893,-93.8418,"Sabine-Pass","LNG-energy-port"),
    ("lakecharles","8767816","Lake Charles Louisiana",30.223612,-93.221664,"Lake-Charles","LNG-chemical-port"),
    ("philadelphia","8545240","Philadelphia Delaware River port",39.933056,-75.14198,"Philadelphia","atlantic-container-port"),
    ("newhaven","8465705","New Haven Connecticut port",41.2833,-72.9083,"New-Haven","new-england-port"),
    ("providence","8454000","Providence Rhode Island port",41.807167,-71.400665,"Providence","new-england-port"),
    ("portlandme","8418150","Portland Maine harbor",43.658054,-70.24416,"Portland-Maine","new-england-energy-port"),
    ("wilmingtonnc","8658120","Wilmington North Carolina port",34.2267,-77.9533,"Wilmington","southeast-container-port"),
    ("sanfrancisco","9414290","San Francisco Bay port",37.806305,-122.46589,"San-Francisco","pacific-container-port"),
    ("oakland","9414750","Alameda Oakland port",37.771954,-122.30026,"Oakland","pacific-container-port"),
    ("redwoodcity","9414523","Redwood City port",37.506813,-122.21191,"Redwood-City","bulk-cargo-port"),
    ("portchicago","9415144","Port Chicago California",38.056,-122.0395,"Port-Chicago","bulk-energy-port"),
    ("sandiego","9410170","San Diego port",32.715557,-117.17667,"San-Diego","pacific-naval-port"),
    ("longbeach","9410678","Long Beach port",33.7478,-118.2158,"Long-Beach","container-port"),
    ("tacoma","9446484","Tacoma Washington port",47.2667,-122.4133,"Tacoma","pacific-northwest-port"),
    ("vancouverwa","9440083","Vancouver Columbia River port",45.631172,-122.69577,"Vancouver","river-bulk-port"),
    ("anchorage","9455920","Anchorage Alaska port",61.2375,-149.8904,"Anchorage","alaska-logistics-port"),
    ("juneau","9452210","Juneau Alaska port",58.2988,-134.4106,"Juneau","alaska-marine-port"),
    ("kahului","1615680","Kahului Hawaii port",20.894945,-156.469,"Kahului","hawaii-island-logistics"),
    ("hilo","1617760","Hilo Hawaii port",19.730278,-155.05556,"Hilo","hawaii-island-logistics"),
]
NOAA_EXPANDED_PORT_PRODUCTS = {
    "charleston":{"water_temperature","air_temperature","wind","air_pressure"},
    "jacksonville":{"water_temperature","air_temperature","wind","air_pressure"},
    "portcanaveral":{"air_temperature","wind","air_pressure"},
    "tampa":{"air_temperature","wind","air_pressure"},
    "mobile":{"water_temperature","air_temperature","air_pressure"},
    "neworleans":{"water_temperature","air_temperature","wind","air_pressure"},
    "portaransas":{"water_temperature","air_temperature","wind","air_pressure"},
    "freeport":{"water_temperature","air_temperature","wind","air_pressure"},
    "sabinepass":{"water_temperature","air_temperature","wind","air_pressure"},
    "lakecharles":{"water_temperature","air_temperature","air_pressure"},
    "philadelphia":{"water_temperature","air_temperature","air_pressure"},
    "newhaven":{"water_temperature","air_temperature","wind","air_pressure"},
    "providence":{"water_temperature","air_temperature","wind","air_pressure"},
    "portlandme":{"water_temperature","air_temperature","wind","air_pressure"},
    "wilmingtonnc":{"water_temperature","air_temperature","air_pressure"},
    "sanfrancisco":{"air_temperature","wind","air_pressure"},
    "oakland":{"water_temperature","air_temperature","wind","air_pressure"},
    "redwoodcity":{"air_temperature","wind","air_pressure"},
    "portchicago":{"water_temperature","air_temperature","wind","air_pressure"},
    "sandiego":{"water_temperature","air_pressure"},
    "longbeach":set(),
    "tacoma":{"water_temperature","air_pressure"},
    "vancouverwa":set(),
    "anchorage":set(),
    "juneau":{"water_temperature","air_temperature","wind","air_pressure"},
    "kahului":{"water_temperature","air_temperature","wind","air_pressure"},
    "hilo":{"air_temperature","wind","air_pressure"},
}
for slug,station,anchor_label,latitude,longitude,port_keyword,port_type in NOAA_EXPANDED_PORT_STATIONS:
    water_layer=f"earth.noaa-water-{slug}"
    NEWS_AND_TRADING_SOURCES.append(noaa_coops_source(
        water_layer,f"NOAA {port_keyword.replace('-',' ')} Port Water Level",
        f"Live NOAA water-level observations at {anchor_label} for port operations, coastal flooding, shipping access, storm surge and supply-chain risk.",
        station,anchor_label,latitude,longitude,[port_keyword,"port","water-level","shipping",port_type],["earth.noaa-tide-stations","earth.marinelink-shipping-news","earth.noaa-nws-active-alerts"],
    ))
    for product,dataset_kind,product_label,product_meaning,product_color in NOAA_PORT_ENVIRONMENT_PRODUCTS:
        if product not in NOAA_EXPANDED_PORT_PRODUCTS[slug]:
            continue
        NEWS_AND_TRADING_SOURCES.append(noaa_coops_source(
            f"earth.noaa-{dataset_kind}-{slug}",f"NOAA {port_keyword.replace('-',' ')} Port {product_label}",
            f"Live NOAA {product_label.lower()} observations at {anchor_label} for {product_meaning}, with exact station coordinates, quality flags, MSA and shipping correlations.",
            station,anchor_label,latitude,longitude,[port_keyword,dataset_kind,"port","marine-weather","shipping"],[water_layer,"earth.marinelink-shipping-news"],
            color=product_color,dataset_kind=dataset_kind,product=product,
        ))

def ndbc_realtime_source(station, latitude, longitude, anchor_label):
    source=contextualize(
        manifest(f"earth.ndbc-{station}-marine", f"NOAA NDBC {anchor_label} Marine Conditions",
            f"Live NOAA buoy {station} wind, gust, wave, pressure, air-temperature and sea-temperature observations at {anchor_label} for offshore energy, shipping, port-approach, hurricane, fisheries and insurance-risk correlation.",
            "maritime", f"https://www.ndbc.noaa.gov/data/realtime2/{station}.txt", "ndbc-realtime", 300000, "#0284c7", 1,
            homepage="https://www.ndbc.noaa.gov/", license_name="NOAA public data"),
        anchor_label, latitude, longitude, "marine-weather", "shipping",
        ["marine-weather", "offshore-energy", "shipping", "hurricane", "sea-state"],
        ["earth.noaa-ndbc-buoys", "earth.noaa-nws-active-alerts", "earth.marinelink-shipping-news", "earth.digitraffic-ais-vessels"],
    )
    source["x-wwv-source"]["stationId"] = station
    return source

NDBC_REALTIME_STATIONS = [
    ('42001', 25.922, -89.638, 'MID GULF - 180 nm South of Southwest Pass, LA'),
    ('42002', 25.95, -93.78, 'WEST GULF - 207 NM East of Brownsville, TX'),
    ('42035', 29.235, -94.41, 'GALVESTON,TX - 22 NM East of Galveston, TX'),
    ('42036', 28.5, -84.505, 'WEST TAMPA - 112 NM WNW of Tampa, FL'),
    ('42039', 28.768, -86.024, 'PENSACOLA - 115NM SSE of Pensacola, FL'),
    ('46026', 37.75, -122.838, 'SAN FRANCISCO - 18NM West of San Francisco, CA'),
    ('51001', 24.475, -162.03, 'NORTHWESTERN HAWAII ONE - 188 NM NW of Kauai Island, HI'),
    ('44009', 38.46, -74.692, 'DELAWARE BAY 26 NM Southeast of Cape May, NJ'),
    ('44025', 40.258, -73.175, 'LONG ISLAND - 30 NM South of Islip, NY'),
    ('44065', 40.368, -73.701, 'New York Harbor Entrance - 15 NM SE of Breezy Point , NY'),
    ('46042', 36.787, -122.408, 'MONTEREY - 27NM WNW of Monterey, CA'),
    ('46059', 38.067, -129.895, 'WEST CALIFORNIA - 357NM West of San Francisco, CA'),
    ('46069', 33.657, -120.227, 'SOUTH SANTA ROSA - 14 NM SW of Santa Rosa Island, CA'),
    ('41004', 32.502, -79.099, 'EDISTO - 41 NM Southeast of Charleston, SC'),
    ('41008', 31.4, -80.866, 'GRAYS REEF - 40 NM Southeast of Savannah, GA'),
    ('41009', 28.508, -80.185, 'CANAVERAL 20 NM East of Cape Canaveral, FL'),
    ('41010', 28.86, -78.478, 'CANAVERAL EAST - 120NM East of Cape Canaveral'),
    ('41013', 33.436, -77.764, 'Frying Pan Shoals, NC'),
    ('41025', 35.026, -75.38, 'Diamond Shoals, NC'),
    ('41044', 21.582, -58.63, 'NE ST MARTIN - 330 NM NE St Martin Is'),
    ('41046', 23.84, -68.34, 'EAST BAHAMAS - 335 NM East of San Salvador Is, Bahamas'),
    ('41047', 27.557, -71.48, 'NE BAHAMAS - 350 NM ENE of Nassau, Bahamas'),
    ('41048', 31.878, -69.722, 'WEST BERMUDA - 240 NM West of Bermuda'),
    ('41049', 27.505, -62.271, 'SOUTH BERMUDA - 300 NM SSE of Bermuda'),
    ('42055', 22.14, -94.112, 'BAY OF CAMPECHE - 214 NM NE of Veracruz, MX'),
    ('42056', 19.82, -84.98, 'Yucatan Basin - 120 NM ESE of Cozumel, MX'),
    ('42057', 16.975, -81.578, 'Western Caribbean - 195 NM WSW of Negril, Jamaica'),
    ('42058', 14.114, -75.949, 'Central Caribbean - 210 NM SSE of Kingston, Jamaica'),
    ('42060', 16.428, -63.21, 'Caribbean Valley - 63 NM WSW of Montserrat'),
    ('46001', 56.296, -148.027, 'WESTERN GULF OF ALASKA - 175NM SE of Kodiak, AK'),
    ('46002', 42.56, -130.523, 'WEST OREGON - 275NM West of Coos Bay, OR'),
    ('46005', 46.147, -131.077, 'WEST WASHINGTON - 300NM West of Aberdeen, WA'),
    ('46006', 40.73, -137.42, 'SOUTHEAST PAPA - 600NM West of Eureka, CA'),
    ('46011', 34.937, -120.999, 'SANTA MARIA - 21NM NW of Point Arguello, CA'),
    ('46015', 42.754, -124.839, 'PORT ORFORD - 15 NM West of Port Orford, OR'),
    ('46022', 40.716, -124.54, 'EEL RIVER - 17NM WSW of Eureka, CA'),
    ('46025', 33.765, -119.077, 'Santa Monica Basin - 33NM WSW of Santa Monica, CA'),
    ('46028', 35.763, -121.9, 'CAPE SAN MARTIN - 55NM West NW of Morro Bay, CA'),
    ('46035', 57.034, -177.468, 'CENTRAL BERING SEA - 310 NM North of Adak, AK'),
    ('46047', 32.418, -119.535, 'TANNER BANK - 121 NM West of San Diego, CA'),
    ('46050', 44.679, -124.535, 'STONEWALL BANK - 20NM West of Newport, OR'),
    ('46053', 34.246, -119.842, 'EAST SANTA BARBARA - 12NM Southwest of Santa Barbara, CA'),
    ('46054', 34.274, -120.468, 'WEST SANTA BARBARA 38 NM West of Santa Barbara, CA'),
    ('46060', 60.571, -146.795, 'WEST ORCA BAY - 8NM NW of Hinchinbrook Is., AK'),
    ('46061', 60.231, -146.84, 'Seal Rocks - Between Montague and Hinchinbrook Islands, AK'),
    ('46066', 52.776, -154.992, 'SOUTH KODIAK - 310NM SSW of Kodiak, AK'),
    ('46070', 55.048, 175.246, 'SOUTHWEST BERING SEA - 142NM NNE OF ATTU IS, AK'),
    ('46071', 51.035, 179.808, 'WESTERN ALEUTIANS - 14NM SOUTH OF AMCHITKA IS, AK'),
    ('46072', 51.645, -172.145, 'CENTRAL ALEUTIANS 230 NM SW Dutch Harbor'),
    ('46073', 54.985, -171.874, 'SOUTHEAST BERING SEA - 205 NM WNW of Dutch Harbor, AK'),
    ('46075', 53.93, -160.763, 'SHUMAGIN ISLANDS - 85NM South of Sand Point, AK'),
    ('46076', 59.508, -148.005, 'CAPE CLEARE - 17 NM South of Montague Is, AK'),
    ('46077', 57.869, -154.211, 'SHELIKOF STRAIT, AK'),
    ('46078', 55.561, -152.599, 'ALBATROSS BANK - 104NM South of Kodiak Is., AK'),
    ('46080', 57.91, -150.129, 'PORTLOCK BANK - 76 NM ENE of Kodiak, AK'),
    ('46081', 60.802, -148.283, 'Western Prince William Sound'),
    ('46082', 59.67, -143.353, 'Cape Suckling - 35 NM SE of Kayak Is, AK'),
    ('46083', 58.276, -138.024, 'FAIRWEATHER GROUND - 105 NM West of Juneau, AK'),
    ('46084', 56.614, -136.04, 'CAPE EDGECUMBE - 25NM SSW of Cape Edgecumbe, AK'),
    ('46085', 55.84, -142.895, 'CENTRAL GULF OF ALASKA - 265NM West of Cape Ommaney, AK'),
    ('46086', 32.504, -118.029, 'SAN CLEMENTE BASIN - 27NM SE Of San Clemente Is, CA'),
    ('46087', 48.493, -124.727, 'Neah Bay - 6 NM North of Cape Flattery, WA (Traffic Separation Lighted Buoy)'),
    ('46088', 48.332, -123.179, 'NEW DUNGENESS - 17 NM NE of Port Angeles, WA'),
    ('46089', 45.928, -125.815, 'TILLAMOOK, OR - 85 NM WNW of Tillamook, OR'),
    ('51000', 23.534, -153.752, 'NORTHERN HAWAII ONE - 245NM NE of Honolulu HI'),
    ('51002', 17.07, -157.755, 'SOUTHWEST HAWAII - 215NM SSW of Hilo, HI'),
    ('51003', 19.151, -160.617, 'WESTERN HAWAII - 205 NM SW of Honolulu, HI'),
    ('51004', 17.504, -152.197, 'SOUTHEAST HAWAII - 205 NM Southeast of Hilo, HI'),
    ('51101', 24.34, -162.073, 'NORTHWESTERN HAWAII TWO - 186 NM NW of Kauai Is., HI'),
    ('41024', 33.837, -78.477, 'Sunset Nearshore, NC'),
    ('41029', 32.803, -79.624, 'Capers Nearshore, SC'),
    ('41033', 32.279, -80.406, 'Fripp Nearshore, SC'),
    ('41038', 34.141, -77.715, 'Wrightsville Beach Nearshore, NC'),
    ('41040', 14.568, -53.037, 'NORTH EQUATORIAL ONE - 470 NM East of Martinique'),
    ('41041', 14.259, -46.052, 'NORTH EQUATORIAL TWO - 890 NM East of Martinique'),
    ('41043', 21.083, -64.853, 'NE PUERTO RICO - 170 NM NNE of San Juan, PR'),
    ('41053', 18.474, -66.099, 'San Juan, PR'),
    ('42012', 30.061, -87.547, 'ORANGE BEACH - 44 NM SE of Mobile, AL'),
    ('42023', 26.01, -83.086, 'West Florida Shelf South Buoy'),
    ('42026', 25.171, -83.475, 'Loop Current Pressure Point Buoy'),
    ('44007', 43.525, -70.14, 'PORTLAND - 12 NM Southeast of Portland, ME'),
    ('44008', 40.5, -69.254, 'NANTUCKET 54 NM Southeast of Nantucket'),
    ('44011', 41.088, -66.546, 'GEORGES BANK 170 NM East of Hyannis, MA'),
    ('44013', 42.346, -70.651, 'BOSTON 16 NM East of Boston, MA'),
    ('44014', 36.603, -74.837, 'VIRGINIA BEACH 64 NM East of Virginia Beach, VA'),
    ('44020', 41.497, -70.283, 'NANTUCKET SOUND'),
    ('44027', 44.284, -67.301, 'Jonesport, ME - 20 NM Southeast of Jonesport, ME'),
    ('44029', 42.523, -70.566, 'Massachusetts Bay'),
    ('44030', 43.179, -70.426, 'Western Maine Shelf'),
    ('44032', 43.715, -69.355, 'Central Maine Shelf'),
    ('44033', 44.055, -68.996, 'Penobscot Bay'),
    ('44034', 44.103, -68.112, 'Eastern Maine Shelf'),
    ('44037', 43.497, -67.876, 'Jordan Basin Gulf of Maine'),
    ('44042', 38.033, -76.335, 'Potomac Chesapeake Bay'),
    ('45001', 48.061, -87.793, 'MID SUPERIOR - 60 NM North Northeast of Hancock, MI'),
    ('45002', 45.344, -86.411, 'North Lake Michigan'),
    ('45004', 47.583, -86.586, 'EAST SUPERIOR - 70 NM Northeast of Marquette, MI'),
    ('45005', 41.677, -82.398, 'WEST ERIE - 16 NM Northwest of Lorain, OH'),
    ('45006', 47.335, -89.793, 'WEST SUPERIOR - 30 NM Northeast of Outer Island, WI'),
    ('45012', 43.621, -77.401, 'East Lake Ontario - 20 NM North Northeast of Rochester, NY'),
    ('45013', 43.098, -87.85, 'Atwater Park Milwaukee Wisconsin'),
    ('46012', 37.356, -122.881, 'HALF MOON BAY - 24 NM South Southwest of San Francisco, CA'),
    ('46013', 38.235, -123.317, 'BODEGA BAY - 48 NM Northwest of San Francisco, CA'),
    ('46014', 39.225, -123.98, 'POINT ARENA - 19 NM North of Point Arena, CA'),
    ('46027', 41.84, -124.382, 'ST GEORGES - 8 NM Northwest of Crescent City, CA'),
    ('46029', 46.148, -124.508, 'COLUMBIA RIVER BAR - 20 NM West of Columbia River Mouth'),
    ('46036', 48.36, -133.94, 'South Nomad British Columbia'),
    ('46041', 47.351, -124.741, 'CAPE ELIZABETH - 45 NM Northwest of Aberdeen, WA')
]
for station, latitude, longitude, anchor_label in NDBC_REALTIME_STATIONS:
    NEWS_AND_TRADING_SOURCES.append(ndbc_realtime_source(station, latitude, longitude, anchor_label))



def federal_register_source(id_, name, description, agency_slug, agency_focus, keywords, related_layers, color="#7c3aed"):
    url=(f"https://www.federalregister.gov/api/v1/documents.json?per_page=50&order=newest&conditions%5Bagencies%5D%5B%5D={agency_slug}")
    source=contextualize(
        manifest(id_,name,description,"economic",url,"federal-register",3600000,color,50,
                 homepage="https://www.federalregister.gov/developers/documentation/api/v1",license_name="US government public data"),
        "Washington DC Federal Register",38.897,-77.036,"regulatory-policy","multi-asset",keywords,related_layers)
    source["x-wwv-source"]["agencyFocus"]=agency_focus
    return source

FEDERAL_REGISTER_AGENCIES = [
    ("earth.federal-register-sec", "Federal Register SEC Documents", "Official SEC Federal Register rules, proposed rules, notices and regulatory actions for securities-market structure, disclosure, trading and enforcement-risk correlation.", "securities-and-exchange-commission", "securities-regulation", ["SEC", "securities", "market-structure", "disclosure"], ["earth.sec-congressional-testimony", "earth.gdacs-alerts"], "#7c3aed"),
    ("earth.federal-register-cftc", "Federal Register CFTC Documents", "Official CFTC Federal Register rules, proposed rules and notices for futures, derivatives, event-contract, clearing and commodity-market correlation.", "commodity-futures-trading-commission", "derivatives-regulation", ["CFTC", "derivatives", "futures", "event-contracts"], ["earth.cftc-wti-crude-positioning", "earth.gdacs-alerts"], "#8b5cf6"),
    ("earth.federal-register-federal-reserve", "Federal Register Federal Reserve Documents", "Official Federal Reserve Federal Register rules, notices and regulatory actions for banking, liquidity, rates and financial-system correlation.", "federal-reserve-system", "banking-monetary-regulation", ["Federal-Reserve", "banking", "liquidity", "rates"], ["earth.federal-reserve-press", "earth.fred-t10y2y"], "#4f46e5"),
    ("earth.federal-register-treasury", "Federal Register Treasury Documents", "Official Treasury Federal Register rules, notices, sanctions-adjacent actions and debt-market regulatory documents for rates, banking and sovereign-risk correlation.", "treasury-department", "treasury-regulation", ["Treasury", "debt-market", "sanctions", "banking"], ["earth.treasury-auction-results", "earth.treasury-tga-cash-flows"], "#334155"),
    ("earth.federal-register-commerce", "Federal Register Commerce Documents", "Official Commerce Department Federal Register rules and notices for trade controls, tariffs, export restrictions, industrial policy and supply-chain correlation.", "commerce-department", "trade-industrial-policy", ["Commerce", "tariffs", "export-controls", "supply-chain"], ["earth.google-news-world-markets", "earth.gdelt-global-news-events"], "#ea580c"),
    ("earth.federal-register-energy", "Federal Register Energy Documents", "Official Energy Department Federal Register rules and notices for energy infrastructure, strategic reserves, grid, LNG, efficiency and commodity-policy correlation.", "energy-department", "energy-policy", ["energy", "DOE", "LNG", "grid", "strategic-reserve"], ["earth.doe-energy-news", "earth.eia-weekly-petroleum-balance"], "#f59e0b"),
    ("earth.federal-register-epa", "Federal Register EPA Documents", "Official EPA Federal Register rules and notices for emissions, power generation, fuels, chemicals, environmental compliance and industrial-cost correlation.", "environmental-protection-agency", "environmental-regulation", ["EPA", "emissions", "power", "chemicals", "environment"], ["earth.eia-weekly-petroleum-balance", "earth.google-news-energy-commodities"], "#16a34a"),
    ("earth.federal-register-fda", "Federal Register FDA Documents", "Official FDA Federal Register rules and notices for drug, device, food, tobacco and healthcare regulatory-risk correlation.", "food-and-drug-administration", "healthcare-regulation", ["FDA", "drugs", "medical-devices", "food-safety"], ["earth.fda-press-releases", "earth.fda-recalls"], "#dc2626"),
    ("earth.federal-register-usda", "Federal Register USDA Documents", "Official USDA Federal Register rules and notices for crop, livestock, food, farm-support, trade and agricultural-commodity correlation.", "agriculture-department", "agriculture-policy", ["USDA", "crops", "livestock", "farm-support", "food"], ["earth.usda-nass-news", "earth.google-news-agriculture-food"], "#65a30d"),
    ("earth.federal-register-transportation", "Federal Register Transportation Documents", "Official Transportation Department Federal Register rules and notices for aviation, rail, trucking, maritime, pipeline, safety and logistics correlation.", "transportation-department", "transportation-regulation", ["DOT", "aviation", "rail", "trucking", "pipeline"], ["earth.faa-press-releases", "earth.freightwaves-logistics-news"], "#0284c7"),
    ("earth.federal-register-labor", "Federal Register Labor Documents", "Official Labor Department Federal Register rules and notices for wages, workplace safety, labor costs, strikes and employment-policy correlation.", "labor-department", "labor-regulation", ["labor", "wages", "workplace-safety", "employment"], ["earth.worldbank-unemployment", "earth.gdelt-global-news-events"], "#9333ea"),
    ("earth.federal-register-interior", "Federal Register Interior Documents", "Official Interior Department Federal Register rules and notices for federal lands, offshore energy, mining, water, wildlife and resource-permitting correlation.", "interior-department", "natural-resources-policy", ["Interior", "offshore-energy", "mining", "federal-lands", "water"], ["earth.usgs-mrds-mineral-sites", "earth.usgs-mrds-mineral-sites"], "#b45309"),
    ("earth.federal-register-fcc", "Federal Register FCC Documents", "Official FCC Federal Register rules and notices for spectrum, telecom, broadband, satellite, media and communications-infrastructure correlation.", "federal-communications-commission", "communications-regulation", ["FCC", "spectrum", "telecom", "broadband", "satellite"], ["earth.google-news-cyber-infrastructure", "earth.gdelt-global-news-events"], "#2563eb"),
    ("earth.federal-register-ftc", "Federal Register FTC Documents", "Official FTC Federal Register rules and notices for competition, consumer protection, advertising, mergers and platform-market correlation.", "federal-trade-commission", "competition-consumer-regulation", ["FTC", "antitrust", "consumer-protection", "mergers"], ["earth.google-news-world-markets", "earth.gdelt-global-news-events"], "#db2777"),
    ("earth.federal-register-homeland-security", "Federal Register Homeland Security Documents", "Official Homeland Security Federal Register rules and notices for border, cybersecurity, emergency-management, infrastructure and supply-chain security correlation.", "homeland-security-department", "security-emergency-policy", ["DHS", "border", "cybersecurity", "emergency-management"], ["earth.google-news-cyber-infrastructure", "earth.gdacs-alerts"], "#dc2626"),
    ("earth.federal-register-hhs", "Federal Register HHS Documents", "Official Health and Human Services Federal Register rules and notices for healthcare, public-health, drug-pricing and medical-system correlation.", "health-and-human-services-department", "healthcare-policy", ["HHS", "healthcare", "public-health", "drug-pricing"], ["earth.fda-press-releases", "earth.google-news-world-markets"], "#ef4444"),
    ("earth.federal-register-hud", "Federal Register HUD Documents", "Official Housing and Urban Development Federal Register rules and notices for housing finance, mortgage, real-estate and community-development correlation.", "housing-and-urban-development-department", "housing-policy", ["HUD", "housing", "mortgages", "real-estate"], ["earth.fred-mortgage30us", "earth.google-news-world-markets"], "#f97316"),
    ("earth.federal-register-state", "Federal Register State Department Documents", "Official State Department Federal Register rules and notices for sanctions, export controls, visas, foreign-policy and geopolitical-risk correlation.", "state-department", "foreign-policy-sanctions", ["State-Department", "sanctions", "export-controls", "geopolitics"], ["earth.google-news-geopolitical-risk", "earth.gdelt-global-news-events"], "#7c2d12"),
    ("earth.federal-register-defense", "Federal Register Defense Documents", "Official Defense Department Federal Register rules and notices for defense procurement, industrial base, cybersecurity and geopolitical-risk correlation.", "defense-department", "defense-industrial-policy", ["Defense", "procurement", "industrial-base", "geopolitics"], ["earth.defensenews-global-defense", "earth.google-news-geopolitical-risk"], "#525252"),
    ("earth.federal-register-justice", "Federal Register Justice Documents", "Official Justice Department Federal Register rules and notices for antitrust, enforcement, sanctions, corporate-crime and compliance-risk correlation.", "justice-department", "legal-enforcement-policy", ["DOJ", "antitrust", "enforcement", "compliance"], ["earth.google-news-world-markets", "earth.gdelt-global-news-events"], "#991b1b"),
    ("earth.federal-register-cfpb", "Federal Register CFPB Documents", "Official CFPB Federal Register rules and notices for consumer credit, banking, payments, lending and financial-compliance correlation.", "consumer-financial-protection-bureau", "consumer-finance-regulation", ["CFPB", "consumer-credit", "banking", "payments"], ["earth.federal-reserve-press", "earth.google-news-world-markets"], "#0f766e"),
    ("earth.federal-register-ferc", "Federal Register FERC Documents", "Official FERC Federal Register rules and notices for power markets, pipelines, LNG, transmission, hydropower and energy-infrastructure correlation.", "federal-energy-regulatory-commission", "energy-market-regulation", ["FERC", "power-markets", "pipelines", "LNG", "transmission"], ["earth.federal-register-energy", "earth.eia-weekly-natural-gas-storage"], "#ca8a04"),
    ("earth.federal-register-nrc", "Federal Register NRC Documents", "Official Nuclear Regulatory Commission Federal Register rules and notices for nuclear power, uranium, reactor licensing, safety and energy-security correlation.", "nuclear-regulatory-commission", "nuclear-regulation", ["NRC", "nuclear", "uranium", "reactor-licensing"], ["earth.keylevels-uranium-ura", "earth.google-news-energy-commodities"], "#84cc16"),
    ("earth.federal-register-stb", "Federal Register Surface Transportation Documents", "Official Surface Transportation Board Federal Register rules and notices for railroads, freight competition, mergers and logistics correlation.", "surface-transportation-board", "rail-freight-regulation", ["railroads", "freight", "logistics", "competition"], ["earth.freightwaves-logistics-news", "earth.railwaygazette-rail-news"], "#78716c"),
    ("earth.federal-register-maritime", "Federal Register Maritime Commission Documents", "Official Federal Maritime Commission Federal Register rules and notices for ocean shipping, carrier alliances, port fees and container-logistics correlation.", "federal-maritime-commission", "maritime-shipping-regulation", ["maritime", "ocean-shipping", "container-freight", "ports"], ["earth.marinelink-shipping-news", "earth.port-la-long-beach-congestion"], "#0891b2"),
    ("earth.federal-register-phmsa", "Federal Register Pipeline Safety Documents", "Official PHMSA Federal Register rules and notices for pipelines, hazardous materials, LNG, fuel transport and energy-logistics safety correlation.", "pipeline-and-hazardous-materials-safety-administration", "pipeline-hazmat-regulation", ["PHMSA", "pipelines", "hazardous-materials", "LNG"], ["earth.federal-register-transportation", "earth.eia-weekly-natural-gas-storage"], "#b45309"),
]
for row in FEDERAL_REGISTER_AGENCIES:
    NEWS_AND_TRADING_SOURCES.append(federal_register_source(*row))



def federal_register_topic_source(id_, name, description, term, topic_focus, keywords, related_layers, color="#7c3aed"):
    query = f'"{term}"' if " " in term else term
    encoded=query.replace(" ", "%20").replace(chr(34), "%22")
    url=(f"https://www.federalregister.gov/api/v1/documents.json?per_page=50&order=newest&conditions%5Bterm%5D={encoded}")
    source=contextualize(
        manifest(id_,name,description,"economic",url,"federal-register",3600000,color,50,
                 homepage="https://www.federalregister.gov/developers/documentation/api/v1",license_name="US government public data"),
        "Washington DC Federal Register",38.897,-77.036,"thematic-regulatory-policy","multi-asset",keywords,related_layers)
    source["x-wwv-source"]["agencyFocus"]=topic_focus
    return source

FEDERAL_REGISTER_TOPICS = [
    ("earth.federal-register-tariffs", "Federal Register Tariff Policy", "Cross-agency Federal Register tariff, customs, trade-remedy and import-policy documents for trade, inflation, equity-sector and supply-chain correlation.", "tariff", "tariff-trade-policy", ["tariffs", "trade-remedies", "imports", "supply-chain"], ["earth.federal-register-commerce", "earth.google-news-world-markets"], "#ea580c"),
    ("earth.federal-register-export-controls", "Federal Register Export Controls", "Cross-agency Federal Register export-control, defense-trade, dual-use technology and sanctions-adjacent documents for semiconductor, defense and geopolitical-risk correlation.", "export control", "export-control-policy", ["export-controls", "dual-use", "semiconductors", "defense-trade"], ["earth.federal-register-commerce", "earth.google-news-semiconductor-technology"], "#dc2626"),
    ("earth.federal-register-sanctions", "Federal Register Sanctions Policy", "Cross-agency Federal Register sanctions, restricted-party, foreign-policy and compliance documents for geopolitical, commodity, shipping and banking-risk correlation.", "sanctions", "sanctions-policy", ["sanctions", "compliance", "geopolitics", "banking"], ["earth.federal-register-state", "earth.google-news-geopolitical-risk"], "#991b1b"),
    ("earth.federal-register-semiconductors", "Federal Register Semiconductor Policy", "Cross-agency Federal Register semiconductor, chip, export-control, industrial-policy and supply-chain documents for technology-equity and geopolitical correlation.", "semiconductor", "semiconductor-policy", ["semiconductors", "chips", "export-controls", "industrial-policy"], ["earth.google-news-semiconductor-technology", "earth.keylevels-semiconductor-smh"], "#2563eb"),
    ("earth.federal-register-critical-minerals", "Federal Register Critical Minerals Policy", "Cross-agency Federal Register critical-minerals, mining, battery-materials, defense-supply-chain and resource-security documents for metals and industrial-policy correlation.", "critical minerals", "critical-minerals-policy", ["critical-minerals", "mining", "battery-metals", "resource-security"], ["earth.usgs-mrds-mineral-sites", "earth.miningcom-battery-metals-news"], "#65a30d"),
    ("earth.federal-register-ai", "Federal Register Artificial Intelligence Policy", "Cross-agency Federal Register artificial-intelligence, algorithm, data-governance, export-control and technology-policy documents for AI-equity and regulatory-risk correlation.", "artificial intelligence", "ai-technology-policy", ["artificial-intelligence", "algorithms", "data-governance", "technology-policy"], ["earth.mittechreview-ai-news", "earth.google-news-cyber-infrastructure"], "#7c3aed"),
    ("earth.federal-register-digital-assets", "Federal Register Digital Asset Policy", "Cross-agency Federal Register digital-asset, crypto, token, payments and financial-market documents for crypto-regulation and market-structure correlation.", "digital assets", "digital-asset-regulation", ["digital-assets", "crypto", "payments", "market-structure"], ["earth.sec-congressional-testimony", "earth.coindesk-crypto-news"], "#f59e0b"),
    ("earth.federal-register-cannabis", "Federal Register Cannabis Policy", "Cross-agency Federal Register cannabis, hemp, controlled-substance, agriculture and healthcare documents for cannabis-equity and regulatory-risk correlation.", "cannabis", "cannabis-regulation", ["cannabis", "hemp", "controlled-substances", "regulation"], ["earth.fda-press-releases", "earth.google-news-world-markets"], "#16a34a"),
    ("earth.federal-register-offshore-wind", "Federal Register Offshore Wind Policy", "Cross-agency Federal Register offshore-wind, leasing, permitting, transmission and marine-environment documents for renewable-energy and infrastructure correlation.", "offshore wind", "offshore-wind-policy", ["offshore-wind", "renewables", "leasing", "transmission"], ["earth.federal-register-interior", "earth.google-news-energy-commodities"], "#0891b2"),
    ("earth.federal-register-pipelines", "Federal Register Pipeline Policy", "Cross-agency Federal Register pipeline, hazardous-materials, LNG, energy-infrastructure and safety documents for oil, gas and logistics correlation.", "pipeline", "pipeline-energy-policy", ["pipelines", "hazardous-materials", "energy-infrastructure", "safety"], ["earth.federal-register-phmsa", "earth.eia-weekly-natural-gas-storage"], "#b45309"),
    ("earth.federal-register-lng", "Federal Register LNG Policy", "Cross-agency Federal Register liquefied-natural-gas, export-terminal, pipeline and energy-security documents for gas, shipping and infrastructure correlation.", "liquefied natural gas", "lng-energy-policy", ["LNG", "natural-gas", "export-terminals", "energy-security"], ["earth.federal-register-ferc", "earth.eia-weekly-natural-gas-storage"], "#0284c7"),
    ("earth.federal-register-ev", "Federal Register Electric Vehicle Policy", "Cross-agency Federal Register electric-vehicle, battery, charging, fuel-economy and industrial-policy documents for auto, battery-metal and energy-transition correlation.", "electric vehicle", "ev-battery-policy", ["electric-vehicles", "batteries", "charging", "fuel-economy"], ["earth.miningcom-battery-metals-news", "earth.google-news-energy-commodities"], "#84cc16"),
]
for row in FEDERAL_REGISTER_TOPICS:
    NEWS_AND_TRADING_SOURCES.append(federal_register_topic_source(*row))



SPECIALIZED_TRADE_RSS_SPECS = [
    ("earth.truckingdive-trucking-news", "Trucking Dive Freight News", "trucking, fleet, driver, freight-capacity and logistics news", "https://www.truckingdive.com/feeds/news/", "economic", "Washington DC trucking media", 38.897, -77.036, "trucking-logistics", "logistics", ["trucking", "freight-capacity", "driver-shortage", "logistics"], ["earth.freightwaves-logistics-news", "earth.federal-register-stb"], "#78716c"),
    ("earth.bankingdive-banking-news", "Banking Dive Financial News", "banking, consumer-credit, payments, regulation and financial-institution news", "https://www.bankingdive.com/feeds/news/", "economic", "Washington DC banking media", 38.897, -77.036, "banking-finance", "financials", ["banking", "consumer-credit", "payments", "regulation"], ["earth.federal-register-cfpb", "earth.fred-totbkcr"], "#0f766e"),
    ("earth.paymentsdive-payments-news", "Payments Dive Payments News", "payments, card networks, fintech, merchant acquiring and digital-transaction news", "https://www.paymentsdive.com/feeds/news/", "economic", "Washington DC payments media", 38.897, -77.036, "payments-fintech", "financials", ["payments", "fintech", "cards", "merchant-acquiring"], ["earth.bankingdive-banking-news", "earth.federal-register-digital-assets"], "#14b8a6"),
    ("earth.cfodive-corporate-finance-news", "CFO Dive Corporate Finance News", "corporate finance, treasury, accounting, risk, cost and capital-allocation news", "https://www.cfodive.com/feeds/news/", "economic", "Washington DC corporate-finance media", 38.897, -77.036, "corporate-finance", "financials", ["CFO", "treasury", "capital-allocation", "costs"], ["earth.google-news-world-markets", "earth.fred-bamlc0a0cm"], "#64748b"),
    ("earth.ciodive-enterprise-tech-news", "CIO Dive Enterprise Technology News", "enterprise technology, cloud, AI adoption, IT spending and digital-transformation news", "https://www.ciodive.com/feeds/news/", "technology", "Washington DC technology media", 38.897, -77.036, "enterprise-technology", "technology", ["CIO", "cloud", "AI", "IT-spending"], ["earth.mittechreview-ai-news", "earth.google-news-cyber-infrastructure"], "#2563eb"),
    ("earth.cybersecuritydive-security-news", "Cybersecurity Dive Security News", "cybersecurity, breaches, vulnerabilities, ransomware, identity and critical-infrastructure security news", "https://www.cybersecuritydive.com/feeds/news/", "technology", "Washington DC cybersecurity media", 38.897, -77.036, "cybersecurity", "technology", ["cybersecurity", "ransomware", "breaches", "critical-infrastructure"], ["earth.google-news-cyber-infrastructure", "earth.federal-register-homeland-security"], "#dc2626"),
    ("earth.hoteldive-travel-news", "Hotel Dive Travel Demand News", "hotel, travel, lodging, tourism-demand and hospitality-industry news", "https://www.hoteldive.com/feeds/news/", "economic", "Washington DC hospitality media", 38.897, -77.036, "travel-demand", "consumer-discretionary", ["hotels", "travel", "tourism", "consumer-demand"], ["earth.retaildive-consumer-news", "earth.google-news-world-markets"], "#f97316"),
    ("earth.restaurantdive-foodservice-news", "Restaurant Dive Foodservice News", "restaurant, foodservice, consumer-demand, labor-cost and food-inflation news", "https://www.restaurantdive.com/feeds/news/", "economic", "Washington DC restaurant media", 38.897, -77.036, "foodservice-demand", "consumer-discretionary", ["restaurants", "foodservice", "consumer-demand", "food-inflation"], ["earth.grocerydive-food-retail-news", "earth.retaildive-consumer-news"], "#ea580c"),
    ("earth.grocerydive-food-retail-news", "Grocery Dive Food Retail News", "grocery, food-retail, packaged-food, consumer-demand and food-inflation news", "https://www.grocerydive.com/feeds/news/", "economic", "Washington DC grocery media", 38.897, -77.036, "food-retail", "consumer-staples", ["grocery", "food-retail", "packaged-food", "food-inflation"], ["earth.google-news-agriculture-food", "earth.retaildive-consumer-news"], "#84cc16"),
    ("earth.solarpowerworld-solar-news", "Solar Power World Solar News", "solar-project, module, inverter, financing, policy and grid-integration news", "https://www.solarpowerworldonline.com/feed/", "energy", "New York renewable-energy media", 40.713, -74.006, "solar-energy", "renewable-energy", ["solar", "renewables", "grid", "project-finance"], ["earth.utilitydive-power-news", "earth.google-news-energy-commodities"], "#facc15"),
    ("earth.hydroreview-hydropower-news", "Hydro Review Hydropower News", "hydropower, dam, water-resource, pumped-storage and grid-reliability news", "https://www.hydroreview.com/feed/", "energy", "New York hydropower media", 40.713, -74.006, "hydropower", "renewable-energy", ["hydropower", "dams", "water", "grid-reliability"], ["earth.utilitydive-power-news", "earth.federal-register-ferc"], "#0284c7"),
    ("earth.powermag-power-generation-news", "Power Magazine Generation News", "power-generation, grid, nuclear, gas, coal, renewables and plant-operations news", "https://www.powermag.com/feed/", "energy", "New York power-market media", 40.713, -74.006, "power-generation", "utilities", ["power-generation", "grid", "nuclear", "natural-gas"], ["earth.utilitydive-power-news", "earth.federal-register-nrc"], "#64748b"),
    ("earth.rigzone-oilgas-news", "Rigzone Oil and Gas News", "oil, gas, offshore drilling, upstream employment, rig activity and energy-project news", "https://www.rigzone.com/news/rss/rigzone_latest.aspx", "energy", "Houston energy media", 29.76, -95.37, "upstream-energy", "energy", ["oil", "natural-gas", "offshore-drilling", "rigs"], ["earth.eia-weekly-petroleum-balance", "earth.keylevels-energy-xle"], "#b45309"),
    ("earth.railwaytech-rail-news", "Railway Technology Rail News", "railway, rolling-stock, freight-rail, passenger-rail and transport-infrastructure news", "https://www.railway-technology.com/feed/", "economic", "London transport-infrastructure media", 51.507, -0.128, "rail-infrastructure", "logistics", ["rail", "freight-rail", "infrastructure", "rolling-stock"], ["earth.railwaygazette-rail-news", "earth.federal-register-stb"], "#78716c"),
    ("earth.airporttech-aviation-news", "Airport Technology Aviation Infrastructure News", "airport, aviation-infrastructure, air-traffic, airport-technology and airline-operations news", "https://www.airport-technology.com/feed/", "aviation", "London aviation-infrastructure media", 51.507, -0.128, "aviation-infrastructure", "aviation", ["airports", "aviation", "air-traffic", "infrastructure"], ["earth.faa-press-releases", "earth.faa-active-airport-events"], "#60a5fa"),
    ("earth.shiptech-maritime-news", "Ship Technology Maritime News", "shipbuilding, maritime technology, ports, vessels and shipping-decarbonization news", "https://www.ship-technology.com/feed/", "maritime", "London maritime-technology media", 51.507, -0.128, "maritime-technology", "shipping", ["ships", "shipbuilding", "ports", "maritime-technology"], ["earth.marinelink-shipping-news", "earth.federal-register-maritime"], "#0891b2"),
    ("earth.healthcaredive-healthcare-news", "Healthcare Dive Healthcare Industry News", "hospitals, insurers, healthcare policy, medical costs and health-system industry news", "https://www.healthcaredive.com/feeds/news/", "economic", "Washington DC healthcare media", 38.897, -77.036, "healthcare-industry", "healthcare", ["healthcare", "hospitals", "insurers", "medical-costs"], ["earth.federal-register-hhs", "earth.fda-press-releases"], "#ef4444"),
    ("earth.semiengineering-semiconductor-news", "Semiconductor Engineering News", "semiconductor design, manufacturing, advanced packaging, lithography and chip-supply-chain technical news", "https://semiengineering.com/feed/", "technology", "Silicon Valley semiconductor media", 37.338, -121.886, "semiconductor-manufacturing", "technology", ["semiconductors", "chip-manufacturing", "packaging", "lithography"], ["earth.google-news-semiconductor-technology", "earth.federal-register-semiconductors"], "#2563eb"),
    ("earth.carboncredits-carbon-market-news", "Carbon Credits Market News", "carbon-credit, carbon-market, offsets, emissions, climate-policy and energy-transition news", "https://carboncredits.com/feed/", "energy", "London carbon-market media", 51.507, -0.128, "carbon-markets", "environmental-commodity", ["carbon-credits", "emissions", "climate-policy", "offsets"], ["earth.google-news-climate-commodity-risk", "earth.federal-register-epa"], "#16a34a"),
    ("earth.pvmagazine-solar-news", "PV Magazine Solar Energy News", "photovoltaic, solar-storage, grid, project, manufacturing and renewable-energy-policy news", "https://www.pv-magazine.com/feed/", "energy", "Berlin solar-energy media", 52.52, 13.405, "solar-energy", "renewable-energy", ["solar", "photovoltaics", "storage", "renewables"], ["earth.solarpowerworld-solar-news", "earth.google-news-energy-commodities"], "#facc15"),
]
for row in SPECIALIZED_TRADE_RSS_SPECS:
    NEWS_AND_TRADING_SOURCES.append(rss_news_source(*row))



INDUSTRIAL_COMMODITY_RSS_SPECS = [
    ("earth.riskinsurance-commercial-insurance-news", "Risk & Insurance Commercial Insurance News", "commercial insurance, workers compensation, catastrophe, cyber, liability and risk-management news", "https://riskandinsurance.com/feed/", "economic", "Philadelphia insurance media", 39.952, -75.165, "commercial-insurance", "insurance", ["insurance", "catastrophe-risk", "cyber-insurance", "liability"], ["earth.insurancejournal-us-market-news", "earth.federal-register-homeland-security"], "#dc2626"),
    ("earth.reinsurancenews-reinsurance-news", "Reinsurance News", "reinsurance, catastrophe-loss, insurance-linked securities, retrocession and global risk-transfer news", "https://www.reinsurancene.ws/feed/", "economic", "London reinsurance media", 51.507, -0.128, "reinsurance-risk-transfer", "insurance", ["reinsurance", "catastrophe-losses", "ILS", "risk-transfer"], ["earth.artemis-catastrophe-insurance-news", "earth.insurancejournal-us-market-news"], "#991b1b"),
    ("earth.insurancebusiness-us-news", "Insurance Business US News", "US insurance, underwriting, broker, claims, catastrophe and specialty-insurance market news", "https://www.insurancebusinessmag.com/us/rss/", "economic", "New York insurance media", 40.713, -74.006, "insurance-markets", "insurance", ["insurance", "underwriting", "claims", "specialty-insurance"], ["earth.insurancejournal-us-market-news", "earth.reinsurancenews-reinsurance-news"], "#f97316"),
    ("earth.commercialobserver-real-estate-news", "Commercial Observer Real Estate News", "commercial real estate, office, multifamily, financing, leasing and property-market news", "https://commercialobserver.com/feed/", "economic", "New York real-estate media", 40.713, -74.006, "commercial-real-estate", "real-estate", ["commercial-real-estate", "office", "multifamily", "property-finance"], ["earth.fred-mortgage30us", "earth.federal-register-hud"], "#f59e0b"),
    ("earth.electrek-ev-energy-news", "Electrek EV and Clean Energy News", "electric vehicles, batteries, charging, solar, storage, Tesla and clean-energy industry news", "https://electrek.co/feed/", "technology", "California clean-technology media", 37.338, -121.886, "ev-clean-energy", "technology", ["electric-vehicles", "batteries", "charging", "clean-energy"], ["earth.miningcom-battery-metals-news", "earth.federal-register-ev"], "#84cc16"),
    ("earth.wattpoultry-poultry-news", "WATTPoultry Industry News", "poultry production, processing, feed, disease, trade and animal-protein market news", "https://www.wattagnet.com/rss", "economic", "Illinois poultry media", 41.878, -87.63, "poultry-protein", "agricultural-commodity", ["poultry", "animal-protein", "feed", "avian-influenza"], ["earth.google-news-agriculture-food", "earth.usda-nass-news"], "#eab308"),
    ("earth.chemeng-chemicals-news", "Chemical Engineering News", "chemical plants, process industries, petrochemicals, industrial operations and engineering technology news", "https://www.chemengonline.com/feed/", "industrial", "New York chemical-industry media", 40.713, -74.006, "chemical-industry", "industrials", ["chemicals", "petrochemicals", "process-industries", "industrial-operations"], ["earth.federal-register-epa", "earth.eia-weekly-petroleum-balance"], "#64748b"),
    ("earth.fertilizerdaily-fertilizer-news", "Fertilizer Daily Market News", "fertilizer, ammonia, nitrogen, potash, phosphate, agricultural-input and crop-cost market news", "https://www.fertilizerdaily.com/feed/", "economic", "Moscow agriculture-input media", 55.756, 37.617, "fertilizer-inputs", "agricultural-commodity", ["fertilizer", "ammonia", "potash", "crop-costs"], ["earth.google-news-agriculture-food", "earth.fred-pmaizmtusdm"], "#65a30d"),
    ("earth.biofuelsdigest-biofuels-news", "Biofuels Digest News", "biofuels, ethanol, renewable diesel, sustainable aviation fuel, feedstocks and low-carbon fuel policy news", "https://www.biofuelsdigest.com/feed/", "energy", "Florida biofuels media", 27.951, -82.457, "biofuels-energy", "energy", ["biofuels", "ethanol", "renewable-diesel", "SAF"], ["earth.google-news-energy-commodities", "earth.fred-pmaizmtusdm"], "#16a34a"),
    ("earth.marinelog-maritime-news", "Marine Log Maritime News", "commercial vessels, shipbuilding, offshore, ports, maritime regulation and shipping-technology news", "https://www.marinelog.com/feed/", "maritime", "New York maritime media", 40.713, -74.006, "commercial-maritime", "shipping", ["vessels", "shipbuilding", "ports", "maritime-regulation"], ["earth.shiptech-maritime-news", "earth.federal-register-maritime"], "#0891b2"),
    ("earth.windpowerengineering-wind-news", "Windpower Engineering News", "wind turbines, wind farms, blades, grid integration, offshore wind and renewable-energy engineering news", "https://www.windpowerengineering.com/feed/", "energy", "Wisconsin wind-energy media", 43.073, -89.401, "wind-energy", "renewable-energy", ["wind-energy", "turbines", "offshore-wind", "grid-integration"], ["earth.federal-register-offshore-wind", "earth.utilitydive-power-news"], "#0284c7"),
    ("earth.solarbuilder-solar-news", "Solar Builder News", "solar construction, installers, modules, inverters, storage, financing and distributed-energy news", "https://solarbuildermag.com/feed/", "energy", "Illinois solar-construction media", 41.878, -87.63, "solar-construction", "renewable-energy", ["solar", "installers", "storage", "distributed-energy"], ["earth.solarpowerworld-solar-news", "earth.pvmagazine-solar-news"], "#facc15"),
    ("earth.cleantechnica-energy-transition-news", "CleanTechnica Energy Transition News", "clean technology, EVs, batteries, solar, wind, energy storage and climate-transition industry news", "https://cleantechnica.com/feed/", "technology", "California clean-technology media", 37.338, -121.886, "energy-transition", "technology", ["clean-technology", "EVs", "solar", "energy-storage"], ["earth.electrek-ev-energy-news", "earth.google-news-energy-commodities"], "#22c55e"),
]
for row in INDUSTRIAL_COMMODITY_RSS_SPECS:
    NEWS_AND_TRADING_SOURCES.append(rss_news_source(*row))



def openfda_enforcement_source(id_, name, description, endpoint, product_kind, keywords, related_layers, color):
    url=f"https://api.fda.gov/{endpoint}/enforcement.json?limit=100&sort=report_date:desc"
    source=contextualize(manifest(id_,name,description,"economic",url,"openfda-enforcement",3600000,color,100,homepage="https://open.fda.gov/apis/",license_name="US government public data"),"United States FDA regulatory center",38.897,-77.036,"product-recall-regulation","healthcare",keywords,related_layers)
    source["x-wwv-source"]["productKind"]=product_kind
    return source

for row in [
    ("earth.openfda-drug-enforcement", "openFDA Drug Recall Enforcement", "Latest FDA drug enforcement recalls with classification severity, firm, reason, distribution, termination status and healthcare/supply-chain trading correlation.", "drug", "drug", ["FDA", "drug-recalls", "pharmaceuticals", "healthcare"], ["earth.fda-recalls", "earth.fda-medwatch"], "#dc2626"),
    ("earth.openfda-food-enforcement", "openFDA Food Recall Enforcement", "Latest FDA food enforcement recalls with classification severity, firm, reason, distribution, termination status and consumer/food-safety trading correlation.", "food", "food", ["FDA", "food-recalls", "food-safety", "consumer-staples"], ["earth.fda-recalls", "earth.grocerydive-food-retail-news"], "#f97316"),
    ("earth.openfda-device-enforcement", "openFDA Medical Device Recall Enforcement", "Latest FDA medical-device enforcement recalls with classification severity, firm, reason, distribution, termination status and healthcare-equipment trading correlation.", "device", "medical-device", ["FDA", "medical-devices", "recalls", "healthcare"], ["earth.fda-medwatch", "earth.healthcaredive-healthcare-news"], "#7c3aed"),
]:
    NEWS_AND_TRADING_SOURCES.append(openfda_enforcement_source(*row))

METRO_HOUSING_METROS = [
    ("35620","New York Metro",40.713,-74.006),
    ("31080","Los Angeles Metro",34.052,-118.244),
    ("16980","Chicago Metro",41.878,-87.630),
    ("19100","Dallas Metro",32.777,-96.797),
    ("26420","Houston Metro",29.760,-95.370),
    ("47900","Washington DC Metro",38.907,-77.037),
    ("33100","Miami Metro",25.762,-80.192),
    ("37980","Philadelphia Metro",39.953,-75.165),
    ("12060","Atlanta Metro",33.749,-84.388),
    ("38060","Phoenix Metro",33.448,-112.074),
    ("41860","San Francisco Metro",37.775,-122.419),
    ("40140","Riverside Metro",33.981,-117.375),
    ("19820","Detroit Metro",42.331,-83.046),
    ("42660","Seattle Metro",47.606,-122.332),
    ("33460","Minneapolis Metro",44.978,-93.265),
    ("41740","San Diego Metro",32.716,-117.161),
    ("45300","Tampa Metro",27.951,-82.457),
    ("19740","Denver Metro",39.739,-104.990),
    ("12580","Baltimore Metro",39.290,-76.612),
    ("41180","St Louis Metro",38.627,-90.199),
    ("16740","Charlotte Metro",35.227,-80.843),
    ("38900","Portland Metro",45.515,-122.679),
    ("41700","San Antonio Metro",29.424,-98.494),
    ("36740","Orlando Metro",28.538,-81.379),
    ("40900","Sacramento Metro",38.582,-121.494),
    ("38300","Pittsburgh Metro",40.441,-79.996),
    ("29820","Las Vegas Metro",36.170,-115.140),
    ("12420","Austin Metro",30.267,-97.743),
    ("34980","Nashville Metro",36.163,-86.782),
    ("26900","Indianapolis Metro",39.768,-86.158),
    ("17140","Cincinnati Metro",39.103,-84.512),
    ("17460","Cleveland Metro",41.499,-81.694),
    ("28140","Kansas City Metro",39.099,-94.579),
    ("18140","Columbus Metro",39.961,-82.999),
    ("33340","Milwaukee Metro",43.039,-87.906),
    ("47260","Virginia Beach Metro",36.853,-75.978),
    ("39300","Providence Metro",41.824,-71.413),
    ("27260","Jacksonville Metro",30.332,-81.656),
    ("36420","Oklahoma City Metro",35.468,-97.516),
    ("39580","Raleigh Metro",35.780,-78.640),
    ("32820","Memphis Metro",35.150,-90.050),
    ("31140","Louisville Metro",38.253,-85.759),
    ("40060","Richmond Metro",37.541,-77.436),
    ("35380","New Orleans Metro",29.951,-90.072),
    ("41620","Salt Lake City Metro",40.761,-111.891),
    ("15380","Buffalo Metro",42.886,-78.879),
    ("25540","Hartford Metro",41.765,-72.673),
    ("13820","Birmingham Metro",33.520,-86.802),
    ("40380","Rochester Metro",43.156,-77.611),
]
METRO_HOUSING_METRICS = [
    ("MEDLISPRI","Median Listing Price","median-listing-price","home-prices","#fb7185",["Realtor","housing","median-listing-price","home-prices"]),
    ("ACTLISCOU","Active Listing Count","active-listings","housing-inventory","#f97316",["Realtor","housing","active-listings","inventory"]),
    ("MEDDAYONMAR","Median Days on Market","days-on-market","housing-liquidity","#a78bfa",["Realtor","housing","days-on-market","liquidity"]),
    ("NEWLISCOU","New Listing Count","new-listings","housing-supply","#38bdf8",["Realtor","housing","new-listings","supply"]),
    ("PRIREDCOU","Price Reduced Count","price-reductions","housing-seller-pressure","#ef4444",["Realtor","housing","price-reductions","seller-pressure"]),
    ("PRIINCCOU","Price Increased Count","price-increases","housing-demand","#22c55e",["Realtor","housing","price-increases","demand"]),
    ("PENLISCOU","Pending Listing Count","pending-listings","housing-demand","#14b8a6",["Realtor","housing","pending-listings","demand"]),
    ("MEDLISPRIPERSQUFEE","Median Listing Price per Square Foot","price-per-square-foot","housing-valuation","#e879f9",["Realtor","housing","price-per-square-foot","valuation"]),
]
METRO_HOUSING_RELATED=["earth.fred-csushpinsa","earth.fred-mortgage30us","earth.fred-houst"]
NEWS_AND_TRADING_SOURCES.extend([
    fred_series_source(metric+code,f"FRED {metro} {metric_name}",theme,asset,keywords+[metro,"metro-housing","real-estate"],METRO_HOUSING_RELATED,anchor_label=metro,latitude=latitude,longitude=longitude,color=color)
    for code,metro,latitude,longitude in METRO_HOUSING_METROS
    for metric,metric_name,theme,asset,color,keywords in METRO_HOUSING_METRICS
])

REGIONAL_FED_SURVEY_SPECS = [
    ("GACDISA066MSFRBNY","FRED New York Empire Manufacturing Current Conditions","New York Fed District",40.713,-74.006,"empire-current","#60a5fa",["Empire-State","regional-Fed","manufacturing","current-conditions"]),
    ("GAFDISA066MSFRBNY","FRED New York Empire Manufacturing Future Conditions","New York Fed District",40.713,-74.006,"empire-future","#93c5fd",["Empire-State","regional-Fed","manufacturing","forward-guidance"]),
    ("GACDFSA066MSFRBPHI","FRED Philadelphia Fed Manufacturing Current Activity","Philadelphia Fed District",39.953,-75.165,"philly-fed-current","#a78bfa",["Philadelphia-Fed","regional-Fed","manufacturing","current-activity"]),
    ("GAFDFSA066MSFRBPHI","FRED Philadelphia Fed Manufacturing Future Activity","Philadelphia Fed District",39.953,-75.165,"philly-fed-future","#c4b5fd",["Philadelphia-Fed","regional-Fed","manufacturing","forward-guidance"]),
    ("BACTSAMFRBDAL","FRED Dallas Fed Manufacturing Current Business Activity","Dallas Fed District",32.777,-96.797,"dallas-fed-current","#fb923c",["Dallas-Fed","regional-Fed","manufacturing","current-activity"]),
    ("FBACTSAMFRBDAL","FRED Dallas Fed Manufacturing Future Business Activity","Dallas Fed District",32.777,-96.797,"dallas-fed-future","#fdba74",["Dallas-Fed","regional-Fed","manufacturing","forward-guidance"]),
    ("COLKSAMFRBDAL","FRED Dallas Fed Manufacturing Current Company Outlook","Dallas Fed District",32.777,-96.797,"dallas-fed-outlook","#f97316",["Dallas-Fed","regional-Fed","manufacturing","company-outlook"]),
    ("FCOLKSAMFRBDAL","FRED Dallas Fed Manufacturing Future Company Outlook","Dallas Fed District",32.777,-96.797,"dallas-fed-future-outlook","#fed7aa",["Dallas-Fed","regional-Fed","manufacturing","forward-guidance"]),
    ("VNWOSAMFRBDAL","FRED Dallas Fed Manufacturing New Orders","Dallas Fed District",32.777,-96.797,"dallas-fed-new-orders","#22c55e",["Dallas-Fed","regional-Fed","manufacturing","new-orders"]),
    ("NEMPSAMFRBDAL","FRED Dallas Fed Manufacturing Employment","Dallas Fed District",32.777,-96.797,"dallas-fed-employment","#38bdf8",["Dallas-Fed","regional-Fed","manufacturing","employment"]),
    ("PRMSAMFRBDAL","FRED Dallas Fed Manufacturing Raw Materials Prices Paid","Dallas Fed District",32.777,-96.797,"dallas-fed-input-prices","#ef4444",["Dallas-Fed","regional-Fed","manufacturing","input-prices","inflation"]),
    ("PFGSAMFRBDAL","FRED Dallas Fed Manufacturing Finished Goods Prices Received","Dallas Fed District",32.777,-96.797,"dallas-fed-output-prices","#f43f5e",["Dallas-Fed","regional-Fed","manufacturing","output-prices","inflation"]),
    ("T10YFF","FRED 10-Year Treasury Minus Fed Funds Yield Spread","Federal Reserve Washington DC",38.895,-77.036,"yield-curve-spread","#facc15",["yield-curve","Treasury","Fed-funds","recession-signal","interest-rates"]),
]
REGIONAL_FED_RELATED=["earth.fred-umcsent","earth.fred-nfci","earth.fred-indpro","earth.fred-payems","earth.fred-cpiaucsl"]
NEWS_AND_TRADING_SOURCES.extend([
    fred_series_source(series,name,theme,"macro",keywords+(["survey","diffusion-index","trading-signal"] if series!="T10YFF" else ["trading-signal"]),REGIONAL_FED_RELATED,anchor_label=anchor,latitude=latitude,longitude=longitude,color=color)
    for series,name,anchor,latitude,longitude,theme,color,keywords in REGIONAL_FED_SURVEY_SPECS
])

REGIONAL_ACTIVITY_DETAIL_SPECS = [
    ("NOCDISA066MSFRBNY","FRED New York Empire Manufacturing Current New Orders","New York Fed District",40.713,-74.006,"empire-new-orders","#22c55e",["Empire-State","regional-Fed","manufacturing","new-orders"]),
    ("NOFDISA066MSFRBNY","FRED New York Empire Manufacturing Future New Orders","New York Fed District",40.713,-74.006,"empire-future-orders","#86efac",["Empire-State","regional-Fed","manufacturing","future-orders"]),
    ("PPCDISA066MSFRBNY","FRED New York Empire Manufacturing Prices Paid","New York Fed District",40.713,-74.006,"empire-input-prices","#ef4444",["Empire-State","regional-Fed","manufacturing","input-prices","inflation"]),
    ("NECDISA066MSFRBNY","FRED New York Empire Manufacturing Employment","New York Fed District",40.713,-74.006,"empire-employment","#38bdf8",["Empire-State","regional-Fed","manufacturing","employment"]),
    ("DTCDISA066MSFRBNY","FRED New York Empire Manufacturing Delivery Time","New York Fed District",40.713,-74.006,"empire-supply-chain","#f97316",["Empire-State","regional-Fed","manufacturing","supply-chain","delivery-times"]),
    ("NOCDFSA066MSFRBPHI","FRED Philadelphia Fed Manufacturing New Orders","Philadelphia Fed District",39.953,-75.165,"philly-fed-new-orders","#22c55e",["Philadelphia-Fed","regional-Fed","manufacturing","new-orders"]),
    ("PPCDFSA066MSFRBPHI","FRED Philadelphia Fed Manufacturing Prices Paid","Philadelphia Fed District",39.953,-75.165,"philly-fed-input-prices","#ef4444",["Philadelphia-Fed","regional-Fed","manufacturing","input-prices","inflation"]),
    ("NECDFSA066MSFRBPHI","FRED Philadelphia Fed Manufacturing Employment","Philadelphia Fed District",39.953,-75.165,"philly-fed-employment","#38bdf8",["Philadelphia-Fed","regional-Fed","manufacturing","employment"]),
    ("SHCDFSA066MSFRBPHI","FRED Philadelphia Fed Manufacturing Shipments","Philadelphia Fed District",39.953,-75.165,"philly-fed-shipments","#06b6d4",["Philadelphia-Fed","regional-Fed","manufacturing","shipments"]),
    ("AWBNDIF066MSFRBPHI","FRED Philadelphia Fed Manufacturing Average Workweek","Philadelphia Fed District",39.953,-75.165,"philly-fed-workweek","#facc15",["Philadelphia-Fed","regional-Fed","manufacturing","workweek","labor"]),
    ("NFBNDIF066MSFRBPHI","FRED Philadelphia Fed Manufacturing Full-Time Employment","Philadelphia Fed District",39.953,-75.165,"philly-fed-fulltime-employment","#60a5fa",["Philadelphia-Fed","regional-Fed","manufacturing","employment"]),
    ("CFNAIDIFF","FRED Chicago Fed National Activity Diffusion Index","Chicago Fed District",41.878,-87.630,"national-activity-diffusion","#c4b5fd",["Chicago-Fed","CFNAI","diffusion-index","growth"]),
    ("CFNAIMA3","FRED Chicago Fed National Activity 3-Month Average","Chicago Fed District",41.878,-87.630,"national-activity-trend","#8b5cf6",["Chicago-Fed","CFNAI","moving-average","growth"]),
    ("CFSBCACTIVITYMFG","FRED Chicago Fed Manufacturing Activity Index","Chicago Fed District",41.878,-87.630,"chicago-manufacturing-activity","#818cf8",["Chicago-Fed","regional-Fed","manufacturing","activity"]),
    ("FRBKCLMCILA","FRED Kansas City Fed Labor Activity Level","Kansas City Fed District",39.099,-94.579,"kc-labor-activity","#fbbf24",["Kansas-City-Fed","labor-market","activity","employment"]),
    ("FRBKCLMCIM","FRED Kansas City Fed Labor Momentum","Kansas City Fed District",39.099,-94.579,"kc-labor-momentum","#fde68a",["Kansas-City-Fed","labor-market","momentum","employment"]),
]
REGIONAL_ACTIVITY_RELATED=["earth.fred-payems","earth.fred-indpro","earth.fred-umcsent","earth.fred-cpiaucsl","earth.fred-nfci"]
NEWS_AND_TRADING_SOURCES.extend([
    fred_series_source(series,name,theme,"macro",keywords+["survey","trading-signal"],REGIONAL_ACTIVITY_RELATED,anchor_label=anchor,latitude=latitude,longitude=longitude,color=color)
    for series,name,anchor,latitude,longitude,theme,color,keywords in REGIONAL_ACTIVITY_DETAIL_SPECS
])

GROWTH_CREDIT_ACTIVITY_SPECS = [
    ("PANDI","FRED Chicago Fed Production and Income Activity","Chicago Fed District",41.878,-87.630,"national-production-income","#a78bfa",["Chicago-Fed","CFNAI","production","income","growth"]),
    ("EUANDH","FRED Chicago Fed Employment Unemployment and Hours Activity","Chicago Fed District",41.878,-87.630,"national-employment-activity","#38bdf8",["Chicago-Fed","CFNAI","employment","hours","labor-market"]),
    ("CANDH","FRED Chicago Fed Consumption and Housing Activity","Chicago Fed District",41.878,-87.630,"national-consumption-housing","#f59e0b",["Chicago-Fed","CFNAI","consumption","housing","growth"]),
    ("SOANDI","FRED Chicago Fed Sales Orders and Inventories Activity","Chicago Fed District",41.878,-87.630,"national-orders-inventories","#22c55e",["Chicago-Fed","CFNAI","orders","inventories","growth"]),
    ("TEMPHELPS","FRED Temporary Help Services Employment","Federal Reserve Washington DC",38.895,-77.036,"temporary-help-employment","#38bdf8",["temporary-help","employment","labor-market","leading-indicator"]),
    ("LNS11300060","FRED Prime-Age Labor Force Participation Rate","Federal Reserve Washington DC",38.895,-77.036,"labor-force-participation","#60a5fa",["prime-age","labor-force-participation","employment","labor-market","macro"]),
    ("T1YFF","FRED 1-Year Treasury Minus Fed Funds Yield Spread","Federal Reserve Washington DC",38.895,-77.036,"front-end-yield-spread","#facc15",["yield-curve","Treasury","Fed-funds","interest-rates","recession-signal"]),
    ("T5YFF","FRED 5-Year Treasury Minus Fed Funds Yield Spread","Federal Reserve Washington DC",38.895,-77.036,"belly-yield-spread","#fde047",["yield-curve","Treasury","Fed-funds","interest-rates","recession-signal"]),
    ("BAA10Y","FRED Moody's Baa Corporate Bond Minus 10-Year Treasury Yield","Federal Reserve Washington DC",38.895,-77.036,"baa-credit-spread","#ef4444",["credit-spreads","corporate-bonds","Baa","risk-premium","credit"]),
    ("BAAFFM","FRED Moody's Baa Corporate Bond Minus Fed Funds Spread","Federal Reserve Washington DC",38.895,-77.036,"baa-policy-spread","#f87171",["credit-spreads","corporate-bonds","Baa","Fed-funds","credit"]),
    ("AAAFFM","FRED Moody's Aaa Corporate Bond Minus Fed Funds Spread","Federal Reserve Washington DC",38.895,-77.036,"aaa-policy-spread","#fb7185",["credit-spreads","corporate-bonds","Aaa","Fed-funds","credit"]),
]
GROWTH_CREDIT_RELATED=["earth.fred-cfnai","earth.fred-payems","earth.fred-unrate","earth.fred-umcsent","earth.fred-nfci","earth.fred-recprousm156n"]
NEWS_AND_TRADING_SOURCES.extend([
    fred_series_source(series,name,theme,"macro",keywords+["trading-signal"],GROWTH_CREDIT_RELATED,anchor_label=anchor,latitude=latitude,longitude=longitude,color=color)
    for series,name,anchor,latitude,longitude,theme,color,keywords in GROWTH_CREDIT_ACTIVITY_SPECS
])

STATE_HOUSING_INVENTORY_STATES=[row for row in FRED_STATE_UNEMPLOYMENT_SPECS if row[0]!="DC"]
NEWS_AND_TRADING_SOURCES.extend([
    fred_series_source(metric+state,f"FRED {state_name} {metric_name}",theme,asset,keywords+[state_name,"state-housing","real-estate"],METRO_HOUSING_RELATED+[f"earth.fred-{state.lower()}sthpi"],anchor_label=f"{state_name} housing market",latitude=latitude,longitude=longitude,color=color)
    for state,state_name,capital,latitude,longitude in STATE_HOUSING_INVENTORY_STATES
    for metric,metric_name,theme,asset,color,keywords in METRO_HOUSING_METRICS
])
NEWS_AND_TRADING_SOURCES.extend([
    fred_series_source(metric+"US",f"FRED United States {metric_name}",theme,asset,keywords+["United States","national-housing","real-estate"],METRO_HOUSING_RELATED,anchor_label="United States housing market",latitude=39.828,longitude=-98.579,color=color)
    for metric,metric_name,theme,asset,color,keywords in METRO_HOUSING_METRICS
])

COUNTY_HOUSING_INVENTORY_COUNTIES=[
    ("06037","Los Angeles County","California",34.052,-118.243),
    ("06059","Orange County","California",33.745,-117.868),
    ("17031","Cook County","Illinois",41.878,-87.630),
    ("48201","Harris County","Texas",29.760,-95.370),
    ("04013","Maricopa County","Arizona",33.448,-112.074),
    ("06073","San Diego County","California",32.716,-117.161),
    ("12086","Miami-Dade County","Florida",25.762,-80.192),
    ("36047","Kings County","New York",40.678,-73.944),
    ("48113","Dallas County","Texas",32.777,-96.797),
    ("36081","Queens County","New York",40.728,-73.795),
    ("06065","Riverside County","California",33.981,-117.376),
    ("53033","King County","Washington",47.606,-122.332),
    ("12011","Broward County","Florida",26.122,-80.137),
    ("06071","San Bernardino County","California",34.108,-117.290),
    ("32003","Clark County","Nevada",36.170,-115.140),
    ("48439","Tarrant County","Texas",32.756,-97.331),
    ("06085","Santa Clara County","California",37.339,-121.885),
    ("26163","Wayne County","Michigan",42.331,-83.046),
    ("06001","Alameda County","California",37.804,-122.271),
    ("42101","Philadelphia County","Pennsylvania",39.953,-75.165),
    ("48029","Bexar County","Texas",29.485,-98.533),
    ("36061","New York County","New York",40.776,-73.967),
    ("25017","Middlesex County","Massachusetts",42.448,-71.255),
    ("06067","Sacramento County","California",38.568,-121.381),
    ("36103","Suffolk County","New York",40.823,-73.103),
    ("12099","Palm Beach County","Florida",26.617,-80.144),
    ("36005","Bronx County","New York",40.849,-73.882),
    ("12057","Hillsborough County","Florida",27.967,-82.399),
    ("12095","Orange County","Florida",28.526,-81.388),
    ("36059","Nassau County","New York",40.716,-73.604),
    ("39049","Franklin County","Ohio",40.001,-82.992),
    ("48453","Travis County","Texas",30.314,-97.748),
    ("27053","Hennepin County","Minnesota",44.977,-93.361),
    ("26125","Oakland County","Michigan",42.587,-83.314),
    ("39035","Cuyahoga County","Ohio",41.448,-81.677),
    ("42003","Allegheny County","Pennsylvania",40.448,-79.972),
    ("49035","Salt Lake County","Utah",40.639,-111.928),
    ("06013","Contra Costa County","California",37.935,-122.025),
    ("51059","Fairfax County","Virginia",38.845,-77.259),
    ("37183","Wake County","North Carolina",35.795,-78.680),
    ("37119","Mecklenburg County","North Carolina",35.225,-80.820),
    ("13121","Fulton County","Georgia",33.833,-84.396),
    ("48085","Collin County","Texas",33.113,-96.691),
    ("24031","Montgomery County","Maryland",39.087,-77.124),
    ("04019","Pima County","Arizona",32.216,-110.958),
    ("15003","Honolulu County","Hawaii",21.372,-157.917),
    ("06019","Fresno County","California",36.744,-119.765),
    ("36119","Westchester County","New York",41.039,-73.805),
    ("29189","St. Louis County","Missouri",38.645,-90.390),
    ("12031","Duval County","Florida",30.299,-81.620),
    ("18097","Marion County","Indiana",39.789,-86.136),
    ("24033","Prince George's County","Maryland",38.909,-76.889),
    ("12103","Pinellas County","Florida",27.900,-82.727),
    ("42071","Lancaster County","Pennsylvania",40.074,-76.292),
    ("13135","Gwinnett County","Georgia",33.954,-84.053),
    ("34003","Bergen County","New Jersey",40.917,-74.057),
    ("36029","Erie County","New York",42.891,-78.793),
    ("55079","Milwaukee County","Wisconsin",43.031,-87.960),
    ("17043","DuPage County","Illinois",41.849,-88.071),
    ("47157","Shelby County","Tennessee",35.131,-89.886),
    ("53053","Pierce County","Washington",47.178,-122.407),
    ("06029","Kern County","California",35.370,-118.942),
    ("48121","Denton County","Texas",33.116,-97.015),
    ("06099","Stanislaus County","California",37.618,-120.956),
    ("26099","Macomb County","Michigan",42.589,-82.958),
    ("06075","San Francisco County","California",37.761,-122.436),
    ("48215","Hidalgo County","Texas",26.236,-98.185),
    ("48141","El Paso County","Texas",31.783,-106.366),
    ("27123","Ramsey County","Minnesota",44.993,-93.106),
    ("34013","Essex County","New Jersey",40.768,-74.216),
    ("34023","Middlesex County","New Jersey",40.484,-74.389),
    ("25027","Worcester County","Massachusetts",42.303,-71.803),
    ("42091","Montgomery County","Pennsylvania",40.169,-75.314),
    ("24005","Baltimore County","Maryland",39.401,-76.602),
    ("06111","Ventura County","California",34.243,-119.025),
    ("39061","Hamilton County","Ohio",39.181,-84.509),
    ("53061","Snohomish County","Washington",47.928,-122.189),
    ("48157","Fort Bend County","Texas",29.620,-95.681),
    ("41051","Multnomah County","Oregon",45.518,-122.591),
    ("25009","Essex County","Massachusetts",42.625,-70.991),
    ("25025","Suffolk County","Massachusetts",42.336,-71.077),
    ("40109","Oklahoma County","Oklahoma",35.526,-97.512),
    ("21111","Jefferson County","Kentucky",38.201,-85.686),
    ("06077","San Joaquin County","California",37.925,-121.302),
    ("13067","Cobb County","Georgia",33.942,-84.558),
    ("06081","San Mateo County","California",37.564,-122.340),
    ("13089","DeKalb County","Georgia",33.790,-84.248),
    ("12071","Lee County","Florida",26.576,-81.852),
    ("36055","Monroe County","New York",43.161,-77.619),
    ("08041","El Paso County","Colorado",38.877,-104.752),
    ("25021","Norfolk County","Massachusetts",42.202,-71.146),
    ("12105","Polk County","Florida",28.042,-81.787),
    ("34017","Hudson County","New Jersey",40.742,-74.061),
    ("29095","Jackson County","Missouri",39.010,-94.444),
    ("47037","Davidson County","Tennessee",36.138,-86.745),
    ("08031","Denver County","Colorado",39.725,-104.950),
    ("17097","Lake County","Illinois",42.312,-87.971),
    ("17197","Will County","Illinois",41.566,-88.059),
    ("11001","District of Columbia","District of Columbia",38.910,-77.014),
    ("35001","Bernalillo County","New Mexico",35.109,-106.618),
    ("01073","Jefferson County","Alabama",33.517,-86.812),
    ("40143","Tulsa County","Oklahoma",36.103,-95.912),
    ("44007","Providence County","Rhode Island",41.857,-71.450),
    ("49049","Utah County","Utah",40.278,-111.750),
    ("26081","Kent County","Michigan",42.962,-85.626),
    ("08005","Arapahoe County","Colorado",39.647,-104.839),
    ("42017","Bucks County","Pennsylvania",40.239,-75.026),
    ("34025","Monmouth County","New Jersey",40.291,-74.149),
    ("34029","Ocean County","New Jersey",39.979,-74.216),
    ("48339","Montgomery County","Texas",30.229,-95.462),
    ("20091","Johnson County","Kansas",38.925,-94.740),
    ("48491","Williamson County","Texas",30.561,-97.717),
    ("12009","Brevard County","Florida",28.225,-80.691),
    ("41067","Washington County","Oregon",45.486,-122.871),
    ("24003","Anne Arundel County","Maryland",39.071,-76.604),
    ("24510","Baltimore City","Maryland",39.314,-76.618),
    ("31055","Douglas County","Nebraska",41.262,-96.070),
    ("08059","Jefferson County","Colorado",39.724,-105.130),
    ("25005","Bristol County","Massachusetts",41.794,-71.109),
    ("42045","Delaware County","Pennsylvania",39.923,-75.349),
    ("34039","Union County","New Jersey",40.659,-74.294),
    ("10003","New Castle County","Delaware",39.679,-75.635),
    ("12101","Pasco County","Florida",28.258,-82.510),
    ("55025","Dane County","Wisconsin",43.076,-89.396),
    ("12127","Volusia County","Florida",29.072,-81.126),
    ("37081","Guilford County","North Carolina",36.067,-79.847),
    ("39153","Summit County","Ohio",41.116,-81.512),
    ("53063","Spokane County","Washington",47.680,-117.369),
    ("39113","Montgomery County","Ohio",39.744,-84.206),
    ("42029","Chester County","Pennsylvania",39.993,-75.678),
    ("25023","Plymouth County","Massachusetts",42.024,-70.856),
    ("45045","Greenville County","South Carolina",34.845,-82.331),
    ("34031","Passaic County","New Jersey",40.924,-74.190),
    ("20173","Sedgwick County","Kansas",37.680,-97.344),
    ("34007","Camden County","New Jersey",39.863,-75.026),
    ("08001","Adams County","Colorado",39.877,-104.921),
    ("17089","Kane County","Illinois",41.928,-88.335),
    ("34027","Morris County","New Jersey",40.859,-74.500),
    ("53011","Clark County","Washington",45.681,-122.562),
    ("18089","Lake County","Indiana",41.519,-87.408),
    ("36085","Richmond County","New York",40.589,-74.137),
    ("16001","Ada County","Idaho",43.612,-116.313),
    ("19153","Polk County","Iowa",41.631,-93.640),
    ("06097","Sonoma County","California",38.412,-122.720),
    ("32031","Washoe County","Nevada",39.534,-119.794),
    ("51153","Prince William County","Virginia",38.692,-77.412),
    ("47093","Knox County","Tennessee",35.972,-83.992),
]
NEWS_AND_TRADING_SOURCES.extend([
    fred_series_source(metric+str(int(fips)),f"FRED {county_name}, {state_name} {metric_name}",theme,asset,keywords+[f"{county_name} {state_name}",state_name,"county-housing","real-estate"],METRO_HOUSING_RELATED,anchor_label=f"{county_name} {state_name} housing market",latitude=latitude,longitude=longitude,color=color)
    for fips,county_name,state_name,latitude,longitude in COUNTY_HOUSING_INVENTORY_COUNTIES
    for metric,metric_name,theme,asset,color,keywords in METRO_HOUSING_METRICS
])

SOURCES.extend(NEWS_AND_TRADING_SOURCES)

# Curated intraday tactical momentum packages (hand-tuned anchors/keywords;
# embedded verbatim so catalog regeneration preserves them byte-for-byte).
for _pkg in load_intraday_packages():
    _pkg["dataSource"].setdefault("headers", dict(YAHOO_BROWSER_HEADERS))
    SOURCES.append(_pkg)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    # Correlation-graph integrity validation (#34): dangling relatedLayers
    # references are hard failures — the graph must never point at layers
    # that do not exist (the tsmc/semiconductor-soxx naming regression
    # class). Orphan packages (zero graph connections) are reported so
    # isolated islands are a deliberate choice, not an accident.
    all_ids = {source["id"] for source in SOURCES}
    dangling = []
    orphans = []
    for source in SOURCES:
        related = (source.get("x-wwv-source") or {}).get("relatedLayers") or []
        missing = [target for target in related if target not in all_ids]
        if missing:
            dangling.append((source["id"], missing))
        if not related:
            orphans.append(source["id"])
    if dangling:
        for source_id, missing in dangling:
            print(f"ERROR: {source_id} references missing layers: {missing}")
        raise SystemExit(
            f"generation aborted: {len(dangling)} packages have dangling relatedLayers references"
        )
    print(f"correlation graph: {len(SOURCES)} packages, {len(orphans)} orphan (no relatedLayers)")

    for source in SOURCES:
        slug = slugify(source["id"].split(".", 1)[1])
        directory = OUT / slug
        directory.mkdir(parents=True, exist_ok=True)
        (directory / "plugin.json").write_text(json.dumps(source, indent=2, sort_keys=True) + "\n")
        readme = (
            f"# {source['name']}\n\n"
            f"WorldWideView Rust data-source package for `{source['id']}`.\n\n"
            f"{source['description']}\n\n"
            f"- Upstream: {source['x-wwv-source']['homepage']}\n"
            f"- Runtime contract: `plugin.json`\n"
            f"- Format adapter: `{source['dataSource']['format']}`\n"
            f"- Poll interval: {source['dataSource']['pollInterval']} ms\n\n"
            "This directory is deliberately repo-ready. To use it as a standalone private repository, copy or split this directory into a repository, clone that repository under a WorldWideView Rust `data-sources/` directory (or another directory listed in `WWV_DATA_SOURCE_DIRS`), and restart `wwv-server`. The Rust ingestion runtime validates the manifest, applies the format adapter, polls the upstream source, normalizes entities into the upstream `GeoEntity` contract, indexes them, and streams them to the globe.\n\n"
            "No credentials are committed here. Keyed sources declare required environment variables in `plugin.json`.\n"
        )
        (directory / "README.md").write_text(readme)

    index = {
        "schema": "wwv-data-source-index/v1",
        "count": len(SOURCES),
        "packages": [
            {
                "id": source["id"],
                "path": f"data-sources/core/{slugify(source['id'].split('.', 1)[1])}",
                "name": source["name"],
                "category": source["category"],
                "format": source["dataSource"]["format"],
            }
            for source in SOURCES
        ],
    }
    (OUT / "index.json").write_text(json.dumps(index, indent=2, sort_keys=True) + "\n")

    # Generation strips presentation enrichment by design — the generator
    # owns structure, enrich_source_presentation owns rendering. Running the
    # enrichment inline kills the recurring hazard where a bare regeneration
    # is committed and every manifest silently reverts to entityType=point
    # (bit three times on 2026-12-04 alone; CI catches it but only after push).
    import subprocess as _sp
    result = _sp.run(
        ["python3", str(Path(__file__).resolve().parent / "enrich_source_presentation.py")],
        capture_output=True, text=True,
    )
    if result.returncode == 0:
        print("enrichment applied inline:", (result.stdout.strip().splitlines() or ["done"])[-1])
    else:
        print("WARNING: inline enrichment failed — run tools/enrich_source_presentation.py manually")

    print(f"wrote {len(SOURCES)} core data-source packages")


if __name__ == "__main__":
    main()
