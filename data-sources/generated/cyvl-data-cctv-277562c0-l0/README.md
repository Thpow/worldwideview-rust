# Cyvl Data — CCTV

WorldWideView Rust data-source package for `arcgis.277562c07f16.l0`.

ArcGIS FeatureServer layer 'CCTV' from 'Cyvl Data'. The purpose of this dataset is to support a road condition map and web application for evaluating roadway assets, identifying maintenance needs, and informing infrastructure planning decisions in Bethany Beach, Delaware. Data exported from Cyvl on 6/26/2025.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=277562c07f16406393bb667c13457752
- Service: https://services3.arcgis.com/89zqHBc7qUEWDZX1/arcgis/rest/services/Cyvl_Data/FeatureServer
- Layer: `CCTV` (`esriGeometryPoint`)
- Owner: `bethanybeach_admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
