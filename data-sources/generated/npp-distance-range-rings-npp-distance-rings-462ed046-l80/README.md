# NPP Distance Range Rings — NPP Distance Rings

WorldWideView Rust data-source package for `arcgis.462ed046c63a.l80`.

ArcGIS FeatureServer layer 'NPP_Distance_Rings' from 'NPP_Distance_Range_Rings'. This layer estimates the approximate 2 mi, 5 mi, 10 mi, and 50 mi distance from an operating commercial nuclear power facility in the United States. Geodesic buffers were created at the listed distances from operating nuclear power facility sites as listed at the following REST Service: https://gis.fema.gov/arcgis/rest/services/Partner/Operating_Nu

- ArcGIS item: https://www.arcgis.com/home/item.html?id=462ed046c63a4c24b639dfefe604b3e1
- Service: https://services.arcgis.com/XG15cJAlne2vxtgt/arcgis/rest/services/NPP_Distance_Range_Rings/FeatureServer
- Layer: `NPP_Distance_Rings` (`esriGeometryPolyline`)
- Owner: `FEMA_HQ_Preparedness_REPP`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
