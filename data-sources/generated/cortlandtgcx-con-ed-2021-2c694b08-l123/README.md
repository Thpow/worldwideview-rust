# Cortlandt GCX — Con Ed 2021

WorldWideView Rust data-source package for `arcgis.2c694b081b2f.l123`.

ArcGIS FeatureServer layer 'Con Ed 2021' from 'CortlandtGCX'. Town of Cortlandt Data Access

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2c694b081b2f4f33825b4b35971fd3b5
- Service: https://services5.arcgis.com/yWYtDThxtLNaVNij/arcgis/rest/services/CortlandtGCX/FeatureServer
- Layer: `Con Ed 2021` (`esriGeometryPoint`)
- Owner: `Cortlandt_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
