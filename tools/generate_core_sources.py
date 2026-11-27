#!/usr/bin/env python3
"""Generate first-party repo-ready data-source package manifests.

Each emitted directory is intentionally self-contained enough to become its own
private git repository: plugin.json is the runtime contract and README.md records
provenance, update behavior, and integration instructions.
"""
import json
import os
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "data-sources" / "core"


def slugify(value):
    return re.sub(r"[^a-z0-9]+", "-", value.lower()).strip("-")


def manifest(id_, name, description, category, url, fmt, poll_ms, color, max_entities,
             mapping=None, headers=None, auth=None, requires=None, array_path=None,
             license_name="public/open data", homepage=None, trust="built-in"):
    data_source = {
        "url": url,
        "method": "GET",
        "pollInterval": poll_ms,
        "format": fmt,
    }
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
            "clusterEnabled": max_entities > 100,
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
 manifest("earth.noaa-nws-active-alerts", "NOAA NWS Active Weather Alerts", "Active United States National Weather Service weather, hydrologic, and marine alerts.", "natural-disaster", "https://api.weather.gov/alerts/active?status=actual&message_type=alert", "geojson", 120000, "#f97316", 2000, homepage="https://www.weather.gov/documentation/services-web-api"),
 manifest("earth.gdacs-alerts", "GDACS Global Disaster Alerts", "Global Disaster Alert and Coordination System earthquake, cyclone, flood, volcano, drought, and tsunami alerts.", "natural-disaster", "https://www.gdacs.org/xml/rss.xml", "gdacs-rss", 600000, "#dc2626", 500, homepage="https://www.gdacs.org/"),
 manifest("earth.noaa-aurora-ovation", "NOAA Aurora Ovation", "NOAA SWPC OVATION auroral oval probability/intensity grid sampled as point entities.", "space", "https://services.swpc.noaa.gov/json/ovation_aurora_latest.json", "json", 300000, "#22c55e", 2500, homepage="https://www.swpc.noaa.gov/products/aurora-30-minute-forecast"),
 manifest("earth.noaa-ndbc-buoys", "NOAA NDBC Ocean Buoys", "NOAA National Data Buoy Center active moored buoys, drifting buoys, coastal stations, and DART tsunami stations.", "maritime", "https://www.ndbc.noaa.gov/activestations.xml", "ndbc-xml", 21600000, "#0ea5e9", 2000, homepage="https://www.ndbc.noaa.gov/"),
 manifest("earth.noaa-tide-stations", "NOAA Tide and Water-Level Stations", "NOAA CO-OPS stations with water-level products.", "maritime", "https://api.tidesandcurrents.noaa.gov/mdapi/prod/webapi/stations.json?type=waterlevels", "json", 86400000, "#38bdf8", 1000, homepage="https://tidesandcurrents.noaa.gov/"),
 manifest("earth.opensky-aircraft", "OpenSky Live Aircraft", "Global ADS-B aircraft state vectors from the OpenSky Network anonymous public API.", "aviation", "https://opensky-network.org/api/states/all", "json-mapped", 30000, "#60a5fa", 8000, mapping=mapping("[0]", "[6]", "[5]", label="[1]", timestamp="[3]", altitude="[7]", heading="[10]", speed="[9]"), array_path="states", homepage="https://opensky-network.org/"),
 manifest("earth.adsb-military-aircraft", "ADS-B Military Aircraft", "Military and government aircraft currently visible through the public ADSB.lol aggregator.", "military", "https://api.adsb.lol/v2/mil", "json", 20000, "#f43f5e", 3000, homepage="https://adsb.lol/"),
 manifest("earth.adsb-ladd-aircraft", "ADS-B LADD Aircraft", "Limited Aircraft Data Display aircraft visible through the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/ladd", "json", 30000, "#818cf8", 2000, homepage="https://adsb.lol/"),
 manifest("earth.digitraffic-ais-vessels", "Baltic Live Cargo and Vessel AIS", "Live Automatic Identification System vessel positions in Finnish and Baltic waters from Digitraffic, including speed, course, heading, MMSI, and navigation status.", "maritime", "https://meri.digitraffic.fi/api/ais/v1/locations", "geojson", 30000, "#0ea5e9", 1500, homepage="https://www.digitraffic.fi/en/marine-traffic/"),
 manifest("earth.digitraffic-live-trains", "Finland Live Freight and Passenger Trains", "Live train positions across the Finnish rail network from Digitraffic, including train number, speed, timestamp, and GPS accuracy.", "infrastructure", "https://rata.digitraffic.fi/api/v1/train-locations.geojson/latest", "geojson", 30000, "#facc15", 1500, homepage="https://www.digitraffic.fi/en/railway-traffic/"),
 manifest("earth.adsb-memphis-cargo-traffic", "Memphis Air Cargo Hub Traffic", "Live aircraft within 200 nautical miles of the Memphis FedEx superhub from the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/point/35.0424/-89.9767/200", "json-mapped", 30000, "#22d3ee", 1000, mapping=mapping("hex", "lat", "lon", label="flight", altitude="alt_geom", heading="track", speed="gs"), array_path="ac", homepage="https://adsb.lol/"),
 manifest("earth.adsb-louisville-cargo-traffic", "Louisville Air Cargo Hub Traffic", "Live aircraft within 200 nautical miles of the Louisville UPS Worldport hub from the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/point/38.1742/-85.7360/200", "json-mapped", 30000, "#22d3ee", 1000, mapping=mapping("hex", "lat", "lon", label="flight", altitude="alt_geom", heading="track", speed="gs"), array_path="ac", homepage="https://adsb.lol/"),
 manifest("earth.adsb-anchorage-cargo-traffic", "Anchorage Transpacific Cargo Traffic", "Live aircraft within 200 nautical miles of Anchorage, a major transpacific freight hub, from the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/point/61.1743/-149.9962/200", "json-mapped", 30000, "#22d3ee", 1000, mapping=mapping("hex", "lat", "lon", label="flight", altitude="alt_geom", heading="track", speed="gs"), array_path="ac", homepage="https://adsb.lol/"),
 manifest("earth.adsb-frankfurt-cargo-traffic", "Frankfurt Air Cargo Hub Traffic", "Live aircraft within 200 nautical miles of Frankfurt Airport's cargo hub from the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/point/50.0379/8.5622/200", "json-mapped", 30000, "#22d3ee", 1000, mapping=mapping("hex", "lat", "lon", label="flight", altitude="alt_geom", heading="track", speed="gs"), array_path="ac", homepage="https://adsb.lol/"),
 manifest("earth.adsb-leipzig-dhl-cargo-traffic", "Leipzig DHL Cargo Hub Traffic", "Live aircraft within 200 nautical miles of the Leipzig/Halle DHL hub from the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/point/51.4239/12.2364/200", "json-mapped", 30000, "#22d3ee", 1000, mapping=mapping("hex", "lat", "lon", label="flight", altitude="alt_geom", heading="track", speed="gs"), array_path="ac", homepage="https://adsb.lol/"),
 manifest("earth.adsb-dubai-cargo-traffic", "Dubai Air Cargo Hub Traffic", "Live aircraft within 200 nautical miles of Dubai's air cargo hub from the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/point/25.2532/55.3657/200", "json-mapped", 30000, "#22d3ee", 1000, mapping=mapping("hex", "lat", "lon", label="flight", altitude="alt_geom", heading="track", speed="gs"), array_path="ac", homepage="https://adsb.lol/"),
 manifest("earth.adsb-hongkong-cargo-traffic", "Hong Kong Air Cargo Hub Traffic", "Live aircraft within 200 nautical miles of Hong Kong International Airport's cargo hub from the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/point/22.3080/113.9185/200", "json-mapped", 30000, "#22d3ee", 1000, mapping=mapping("hex", "lat", "lon", label="flight", altitude="alt_geom", heading="track", speed="gs"), array_path="ac", homepage="https://adsb.lol/"),
 manifest("earth.adsb-singapore-cargo-traffic", "Singapore Air Cargo Hub Traffic", "Live aircraft within 200 nautical miles of Singapore Changi's cargo hub from the public ADSB.lol aggregator.", "aviation", "https://api.adsb.lol/v2/point/1.3644/103.9915/200", "json-mapped", 30000, "#22d3ee", 1000, mapping=mapping("hex", "lat", "lon", label="flight", altitude="alt_geom", heading="track", speed="gs"), array_path="ac", homepage="https://adsb.lol/"),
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

def main():
    OUT.mkdir(parents=True, exist_ok=True)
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
    print(f"wrote {len(SOURCES)} core data-source packages")


if __name__ == "__main__":
    main()
