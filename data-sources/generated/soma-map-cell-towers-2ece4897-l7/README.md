# SOMA Map — Cell Towers

WorldWideView Rust data-source package for `arcgis.2ece4897a0d9.l7`.

ArcGIS FeatureServer layer 'Cell_Towers' from 'SOMA Map'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2ece4897a0d9418c89dfaee421abdb8e
- Service: https://services9.arcgis.com/iPVcxPQfiUYCU7y7/arcgis/rest/services/SOMA_LeeCAD_gdb/FeatureServer
- Layer: `Cell_Towers` (`esriGeometryPoint`)
- Owner: `e911director`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
