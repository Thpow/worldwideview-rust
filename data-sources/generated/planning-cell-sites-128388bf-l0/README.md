# Planning — Cell Sites

WorldWideView Rust data-source package for `arcgis.128388bf930a.l0`.

ArcGIS FeatureServer layer 'Cell Sites' from 'Planning'. Planning

- ArcGIS item: https://www.arcgis.com/home/item.html?id=128388bf930a4777a5c8023f40bf61c6
- Service: https://services5.arcgis.com/NUp4yl2gULzlAcEm/arcgis/rest/services/Planning/FeatureServer
- Layer: `Cell Sites` (`esriGeometryPoint`)
- Owner: `infgis_sanjuancap`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
