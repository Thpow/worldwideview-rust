# public features — Localized Hazards

WorldWideView Rust data-source package for `arcgis.03354cc40435.l0`.

ArcGIS FeatureServer layer 'Localized Hazards' from 'public_features'. Public feed of emergency public information from the County of San Diego Office of Emergency Services

- ArcGIS item: https://www.arcgis.com/home/item.html?id=03354cc404354cb083d44f9c3339f2b7
- Service: https://services1.arcgis.com/1vIhDJwtG5eNmiqX/arcgis/rest/services/public_features/FeatureServer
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
