# Public Emergency Map Local Hazard View — Local Hazard

WorldWideView Rust data-source package for `arcgis.c7f384f0e179.l0`.

ArcGIS FeatureServer layer 'Local Hazard' from 'Public Emergency Map Local Hazard View'. The impact points for an emergency incident.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c7f384f0e1794520a47235bc7b7326f9
- Service: https://services.arcgis.com/RmCCgQtiZLDCtblq/arcgis/rest/services/Public_Emergency_Map_Local_Hazard_View/FeatureServer
- Layer: `Local Hazard` (`esriGeometryPoint`)
- Owner: `laco_eoc_services`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
