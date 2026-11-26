# Emergency Calls for Service 2023

WorldWideView Rust data-source package for `arcgis.aba4e713a442.l0`.

ArcGIS FeatureServer layer 'Emergency_Calls_for_Service_2023' from 'Emergency_Calls_for_Service_2023'. Data from City of New Orleans Open Data Portal. Calls for service to New Orleans Police Department in 2023. Data here only includes calls that were coded as priority 2 (emergency) or priority 3 (officer needs assistance), excluding calls coded as priority 0 or priority 1. Data clipped to Hoffman Triangle neighborhood.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=aba4e713a4424025adf0792c31ba23cc
- Service: https://services6.arcgis.com/RDwj07EIWs41gxeI/arcgis/rest/services/Emergency_Calls_for_Service_2023/FeatureServer
- Layer: `Emergency_Calls_for_Service_2023` (`esriGeometryPoint`)
- Owner: `gtian@uno.edu_UNOLA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
