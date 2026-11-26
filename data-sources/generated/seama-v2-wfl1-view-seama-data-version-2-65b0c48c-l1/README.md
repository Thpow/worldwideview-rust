# SEAMA view — SEAMA Data Version 2

WorldWideView Rust data-source package for `arcgis.65b0c48cf5c5.l1`.

ArcGIS FeatureServer layer 'SEAMA Data Version 2' from 'SEAMA_V2_WFL1_view'. The Southeast Asia Militant Atlas documents all publicly available data on terrorism and militancy in Southeast Asia. These incidents may include successful attacks, terrorist attacks, militant surrenders, and foiled plots.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=65b0c48cf5c54aee8e6bc1c0b2aaaeda
- Service: https://services8.arcgis.com/wob6iJd2iDqpzlOq/arcgis/rest/services/SEAMA_V2_WFL1_view/FeatureServer
- Layer: `SEAMA Data Version 2` (`esriGeometryPoint`)
- Owner: `Kenneth_Yeo_YYR`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
