# UT Disaster History — UT Demographics

WorldWideView Rust data-source package for `arcgis.d8c480dcb927.l8`.

ArcGIS FeatureServer layer 'UT Demographics' from 'UT Disaster History_WFL1'. Disaster history, by county, for Utah

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d8c480dcb9274937ad03af032f57d8b8
- Service: https://services.arcgis.com/XG15cJAlne2vxtgt/arcgis/rest/services/UT_Disaster_History_WFL1/FeatureServer
- Layer: `UT Demographics` (`esriGeometryPolygon`)
- Owner: `FEMA_Region8_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
