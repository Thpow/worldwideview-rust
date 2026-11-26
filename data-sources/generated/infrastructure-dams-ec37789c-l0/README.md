# Infrastructure — Dams

WorldWideView Rust data-source package for `arcgis.ec37789c12cc.l0`.

ArcGIS FeatureServer layer 'Dams' from 'Infrastructure'. Catchment Infrastructure

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ec37789c12cc419aba2c10b549128d65
- Service: https://services5.arcgis.com/Q30tf0a6t7ohoNxg/arcgis/rest/services/Infrastructure/FeatureServer
- Layer: `Dams` (`esriGeometryPoint`)
- Owner: `simionkiprop`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
