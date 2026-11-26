# Regulamento RPA — Points

WorldWideView Rust data-source package for `arcgis.5ea68ce25aaf.l1`.

ArcGIS FeatureServer layer 'Points' from 'Regulamento_RPA_WFL1'. Regulamento dos Remotely Piloted Aircraft Systems (RPAS) em Lisboa

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5ea68ce25aaf40f1b6be39084327864e
- Service: https://services9.arcgis.com/hDYQF3VqUAcAfPW2/arcgis/rest/services/Regulamento_RPA_WFL1/FeatureServer
- Layer: `Points` (`esriGeometryPoint`)
- Owner: `urbanlabims`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
