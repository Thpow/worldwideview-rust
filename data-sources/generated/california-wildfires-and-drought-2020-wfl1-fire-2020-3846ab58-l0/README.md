# California Wildfires and Drought 2020 — Fire 2020

WorldWideView Rust data-source package for `arcgis.3846ab58f120.l0`.

ArcGIS FeatureServer layer 'Fire_2020' from 'California Wildfires and Drought 2020_WFL1'. This map shows wildfires and drought in California in 2020.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3846ab58f12046e996ccacd6527916ff
- Service: https://services6.arcgis.com/tuxY7TQIaDhLWARO/arcgis/rest/services/California_Wildfires_and_Drought_2020_WFL1/FeatureServer
- Layer: `Fire_2020` (`esriGeometryPolygon`)
- Owner: `IDM802167102_ohiostate`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
