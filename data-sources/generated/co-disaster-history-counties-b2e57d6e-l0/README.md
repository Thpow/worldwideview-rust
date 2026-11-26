# CO Disaster History — Counties

WorldWideView Rust data-source package for `arcgis.b2e57d6e12c7.l0`.

ArcGIS FeatureServer layer 'Counties' from 'CO Disaster History'. Disaster Declaration History of Colorado, by county

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b2e57d6e12c7411e97cf52d7e7fb3a42
- Service: https://services.arcgis.com/XG15cJAlne2vxtgt/arcgis/rest/services/CO_Disaster_History/FeatureServer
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
