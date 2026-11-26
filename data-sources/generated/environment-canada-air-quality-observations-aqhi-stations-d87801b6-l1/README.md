# Environment Canada Air Quality Observations — aqhi stations

WorldWideView Rust data-source package for `arcgis.d87801b6f04c.l1`.

ArcGIS FeatureServer layer 'aqhi_stations' from 'Environment Canada Air Quality Observations'. Environment Canada Air Quality Observations

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d87801b6f04c46218da86d4840425b01
- Service: https://services.arcgis.com/wjcPoefzjpzCgffS/arcgis/rest/services/Environment_Canada_Air_Quality_Observations/FeatureServer
- Layer: `aqhi_stations` (`esriGeometryPoint`)
- Owner: `awatts@esri.ca_EsriCanada`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
