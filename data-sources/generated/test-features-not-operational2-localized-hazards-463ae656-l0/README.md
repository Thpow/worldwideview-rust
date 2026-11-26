# Test Features Not Operational2 — Localized Hazards

WorldWideView Rust data-source package for `arcgis.463ae6564009.l0`.

ArcGIS FeatureServer layer 'Localized Hazards' from 'Test_Features_Not_Operational2'. This is a temporary test feature service. Data is for testing only and does not indicate a real emergency.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=463ae656400944fcb2c5be73ff64071c
- Service: https://services1.arcgis.com/1vIhDJwtG5eNmiqX/arcgis/rest/services/public_features_BACKUP1/FeatureServer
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
