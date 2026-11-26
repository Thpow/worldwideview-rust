# LL Communications USA — County Master SJ

WorldWideView Rust data-source package for `arcgis.06cf5f210aa7.l1`.

ArcGIS FeatureServer layer 'CountyMaster_SJ' from 'LL_Communications_USA'. Dataset contains # of cell towers, AM transmission towers, PSAP's, and Microwave Service Towers. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=06cf5f210aa749ee9bacd4c24219f42b
- Service: https://services.arcgis.com/XG15cJAlne2vxtgt/arcgis/rest/services/LL_Communications_USA/FeatureServer
- Layer: `CountyMaster_SJ` (`esriGeometryPolygon`)
- Owner: `FEMA_MAC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
