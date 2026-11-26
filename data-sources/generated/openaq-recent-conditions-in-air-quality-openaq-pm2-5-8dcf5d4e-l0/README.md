# OpenAQ Recent Conditions in Air Quality — OpenAQ - PM2.5

WorldWideView Rust data-source package for `arcgis.8dcf5d4e124f.l0`.

ArcGIS FeatureServer layer 'OpenAQ - PM2.5' from 'OpenAQ Recent Conditions in Air Quality'. This layer shows the latest values for global air quality from ground-based monitoring stations compiled by OpenAQ and updated hourly.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8dcf5d4e124f480fa8c529fbe25ba04e
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/Air_Quality_PM25_Latest_Results/FeatureServer
- Layer: `OpenAQ - PM2.5` (`esriGeometryPoint`)
- Owner: `esri_livefeeds2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
