# Emergency Call Pathways — Call Pathway

WorldWideView Rust data-source package for `arcgis.bd5c6fd37ab6.l0`.

ArcGIS FeatureServer layer 'Call_Pathway' from 'Emergency Call Pathways'. Visual representation of the pathway that an emergency call takes from the routing facility to the appropriate public safety answering point. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bd5c6fd37ab6483e80dc57834807075a
- Service: https://services3.arcgis.com/3NvWZvRqANiCzqqd/arcgis/rest/services/Emergency_Call_Pathways/FeatureServer
- Layer: `Call_Pathway` (`esriGeometryPolyline`)
- Owner: `agio_admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
