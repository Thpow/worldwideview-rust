# Cellular Towers — Cell Towers

WorldWideView Rust data-source package for `arcgis.8f6149836101.l0`.

ArcGIS FeatureServer layer 'Cell Towers' from 'CellularTowers'. Map file of cellular towers throughout Fauquier County VA

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8f6149836101479d88f84fb9812b3ddd
- Service: https://services.arcgis.com/oAoeYJ1kqmAwcEC2/arcgis/rest/services/CellularTowers/FeatureServer
- Layer: `Cell Towers` (`esriGeometryPoint`)
- Owner: `dan.stell`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
