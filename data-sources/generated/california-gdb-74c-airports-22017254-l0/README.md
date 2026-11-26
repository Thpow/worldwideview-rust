# California 74c — Airports

WorldWideView Rust data-source package for `arcgis.22017254c799.l0`.

ArcGIS FeatureServer layer 'Airports' from 'California_gdb_74c'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=22017254c799437d9067dccd54047422
- Service: https://services9.arcgis.com/8NPSgs1gYMbCRQid/arcgis/rest/services/California_gdb_74c/FeatureServer
- Layer: `Airports` (`esriGeometryPoint`)
- Owner: `support_hive9`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
