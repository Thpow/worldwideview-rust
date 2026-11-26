# Damage Assessment Jun2018 — Commercial Buildings

WorldWideView Rust data-source package for `arcgis.d69c93f936df.l0`.

ArcGIS FeatureServer layer 'Commercial Buildings' from 'DamageAssessment_Jun2018'. This feature service is used by the Hurricane Damage Assessment Dashboard.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d69c93f936df4b5cb6c80aa257c86a3c
- Service: https://services2.arcgis.com/j80Jz20at6Bi0thr/arcgis/rest/services/DamageAssessment_Jun2018/FeatureServer
- Layer: `Commercial Buildings` (`esriGeometryPoint`)
- Owner: `Learn_ArcGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
