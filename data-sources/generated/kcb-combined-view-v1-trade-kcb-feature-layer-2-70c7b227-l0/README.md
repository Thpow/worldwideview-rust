# KCB_combined_view_v1: TRADE KCB Feature Layer 2

WorldWideView Rust data-source package for `arcgis.70c7b2278983.l0`.

ArcGIS FeatureServer layer 'TRADE KCB Feature Layer 2' from 'KCB_combined_view_v1'. Combination of data from survey v1 (stop pulling on Sept 30, 2024), survey v2, survey 3.1 available publicly. This view layer is used by the main dashboard to display all information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=70c7b22789834edba80245fb3e9de605
- Service: https://services5.arcgis.com/UL4EDwKAA9Hqxr78/arcgis/rest/services/KCB_V2_view_v1/FeatureServer
- Layer: `TRADE KCB Feature Layer 2` (`esriGeometryPoint`)
- Owner: `ecs-trade_csusr`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
