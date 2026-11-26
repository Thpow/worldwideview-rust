# Emergency Map vMapbox optimized AGOL view — Localized Hazards

WorldWideView Rust data-source package for `arcgis.1cffff16e784.l0`.

ArcGIS FeatureServer layer 'Localized Hazards' from 'Emergency Map vMapbox_optimized AGOL view'. Public feed of emergency public information from the County of San Diego Office of Emergency Services. This public hosted feature service view utilizes the Mapbox Emergency Map schema, and will be replaced with a new view using the AGOL Emergency Map schema after the mobile app update. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1cffff16e7844e83813ecda158803420
- Service: https://services1.arcgis.com/1vIhDJwtG5eNmiqX/arcgis/rest/services/Emergency_Map_vMapbox_optimized_AGOL_view/FeatureServer
- Layer: `Localized Hazards` (`esriGeometryPoint`)
- Owner: `oes_services`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
