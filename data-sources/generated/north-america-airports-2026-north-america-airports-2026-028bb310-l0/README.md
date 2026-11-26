# North America Airports 2026

WorldWideView Rust data-source package for `arcgis.028bb3108154.l0`.

ArcGIS FeatureServer layer 'North America Airports 2026' from 'North America Airports 2026'. This map shows the 2,537 airports across North America (Canada, the United States, and Mexico), classified as Large, Medium, or Small, with 2024 passenger counts included for large airports. The dataset is derived from OurAirports and was assembled by the Commission for Environmental Cooperation. Heliports, seaplane bases, balloonports, and closed 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=028bb310815442e39178eef7eaafbaaa
- Service: https://services7.arcgis.com/oF9CDB4lUYF7Um9q/arcgis/rest/services/North_American_Airports_2026/FeatureServer
- Layer: `North America Airports 2026` (`esriGeometryPoint`)
- Owner: `CECAtlas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
