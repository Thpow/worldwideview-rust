# TR AllBuoys — Buoy

WorldWideView Rust data-source package for `arcgis.4db9a6196824.l1`.

ArcGIS FeatureServer layer 'Buoy' from 'TR_AllBuoys'. Buoys Around Table Rock Lake

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4db9a619682442bfa504ea18c7120940
- Service: https://services3.arcgis.com/2EWGcXO6Zo4cY7pS/arcgis/rest/services/TR_AllBuoys/FeatureServer
- Layer: `Buoy` (`esriGeometryPoint`)
- Owner: `swl_ops_tr_jrt`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
