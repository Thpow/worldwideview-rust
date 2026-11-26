# Water Utility — Hydrant

WorldWideView Rust data-source package for `arcgis.9591dc682c19.l1`.

ArcGIS FeatureServer layer 'Hydrant' from 'WaterUtility'. Fictional Water Utility Data for the Fort Rawlins Campus. This layer powers several web maps and apps. The layer contains data for Hydrants, Service Connections, Valve Mains, Mains, and Laterals. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9591dc682c1942fab4456ebf81841826
- Service: https://services6.arcgis.com/BOyjo7Mr9GJrhrDr/arcgis/rest/services/WaterUtility/FeatureServer
- Layer: `Hydrant` (`esriGeometryPoint`)
- Owner: `vanderson_NGF`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
