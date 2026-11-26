# CO Disaster History — Counties (FEMA Region8 GIS)

WorldWideView Rust data-source package for `arcgis.08029082269c.l0`.

ArcGIS FeatureServer layer 'Counties' from 'CO Disaster History_WFL1'. Disaster history for COlorado, by county

- ArcGIS item: https://www.arcgis.com/home/item.html?id=08029082269c4e21a5eb91b8b6ec1d56
- Service: https://services.arcgis.com/XG15cJAlne2vxtgt/arcgis/rest/services/CO_Disaster_History_WFL1/FeatureServer
- Layer: `Counties` (`esriGeometryPolygon`)
- Owner: `FEMA_Region8_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
