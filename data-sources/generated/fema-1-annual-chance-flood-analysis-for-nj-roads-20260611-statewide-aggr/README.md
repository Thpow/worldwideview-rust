# RU ATL

WorldWideView Rust data-source package for `arcgis.dcfac861949b.l0`.

ArcGIS FeatureServer layer 'RU_ATLANTIC_Roads_FEMA_1pct_IA_NJ' from 'FEMA 1% Annual Chance Flood Analysis for NJ Roads 20260611 - Statewide Aggregation and Web App Version (Rutgers)'. Inundation analysis for New Jersey roadways conducted by Rutgers University using the FEMA 1% Annual Chance Flood Surface (Rutgers) and NJ Office of GIS's Road Centerlines of NJ – Next Gen (911). Suitable for aggregating at the state level and for use with web applications.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dcfac861949b455c946cf0b4c69c1af7
- Service: https://services1.arcgis.com/ze0XBzU1FXj94DJq/arcgis/rest/services/RU_Cnty_Roads_FEMA_1pct_IA_NJ_gdb/FeatureServer
- Layer: `RU_ATLANTIC_Roads_FEMA_1pct_IA_NJ` (`esriGeometryPolyline`)
- Owner: `dejonra_rutgers`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
