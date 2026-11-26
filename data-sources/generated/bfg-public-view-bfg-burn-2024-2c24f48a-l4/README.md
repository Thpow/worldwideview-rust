# BFG Public View — BFG Burn 2024

WorldWideView Rust data-source package for `arcgis.2c24f48a5d47.l4`.

ArcGIS FeatureServer layer 'BFG_Burn_2024' from 'BFG_Public_View'. Geodatabase containing 2024 and 2025 burn and training data for the Community-Based Beneficial Fire Data Project. Includes spatial and tabular data compiled from non-agency partners across California. Last updated April 30, 2026.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2c24f48a5d4747e480afc27a06f330e1
- Service: https://services5.arcgis.com/qxVgWoLplcnIDwZd/arcgis/rest/services/BFG24_April25_Update_view/FeatureServer
- Layer: `BFG_Burn_2024` (`esriGeometryPoint`)
- Owner: `abustos_WRTC_Hayfork`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
