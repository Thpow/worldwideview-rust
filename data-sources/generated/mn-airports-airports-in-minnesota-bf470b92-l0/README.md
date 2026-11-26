# MN Airports — Airports in Minnesota

WorldWideView Rust data-source package for `arcgis.bf470b92d5e9.l0`.

ArcGIS FeatureServer layer 'Airports_in_Minnesota' from 'MN Airports'. Pilots use this data to gather information about the places they intend to land. Others may use this data to be aware of airspace concerns for operating drones or constructing towers or power lines.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bf470b92d5e94a6db5767884c3221be1
- Service: https://services6.arcgis.com/LyXdba4tfkxQrOPG/arcgis/rest/services/MN_Airports/FeatureServer
- Layer: `Airports_in_Minnesota` (`esriGeometryPoint`)
- Owner: `mitch.politiske_tkda`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
