# General Datasets — Weather Stations

WorldWideView Rust data-source package for `arcgis.018822c2e44b.l6`.

ArcGIS FeatureServer layer 'Weather_Stations' from 'General Datasets'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=018822c2e44b4b6d952e33a9b1eca3a7
- Service: https://services5.arcgis.com/C98wnKK8vBSvSukt/arcgis/rest/services/General_Datasets/FeatureServer
- Layer: `Weather_Stations` (`esriGeometryPoint`)
- Owner: `oferil`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
