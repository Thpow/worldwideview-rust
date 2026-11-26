# Transit Routes and Stops Open Data — Bus Stops

WorldWideView Rust data-source package for `arcgis.e5f7069b7774.l5`.

ArcGIS FeatureServer layer 'Bus Stops' from 'Transit Routes and Stops Open Data'. Sarnia Transit Routes, Stops and Schedules

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e5f7069b77744446b1deeda263483055
- Service: https://services1.arcgis.com/ICybsLmBXrZCZV3x/arcgis/rest/services/Transit_Routes_and_Stops_view/FeatureServer
- Layer: `Bus Stops` (`esriGeometryPoint`)
- Owner: `troy.fox`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
