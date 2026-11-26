# PSDW Incidents ProdA — Callsfor Service

WorldWideView Rust data-source package for `arcgis.cee99a41b7aa.l0`.

ArcGIS FeatureServer layer 'CallsforService' from 'PSDWIncidents_ProdA'. Crime Data from Data Warehouse containing crime incidents of Offenses and Calls for Service.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cee99a41b7aa4e8eb8f281497e428b94
- Service: https://services3.arcgis.com/TsynfzBSE6sXfoLq/arcgis/rest/services/PSDWIncidents_ProdA/FeatureServer
- Layer: `CallsforService` (`esriGeometryPoint`)
- Owner: `ChesterfieldVA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
