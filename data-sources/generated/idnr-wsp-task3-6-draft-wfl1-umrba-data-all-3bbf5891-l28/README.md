# IDNR WSP Task3 6 — UMRBA data ALL

WorldWideView Rust data-source package for `arcgis.3bbf58915f47.l28`.

ArcGIS FeatureServer layer 'UMRBA_data_ALL' from 'IDNR_WSP_Task3_6_DRAFT_WFL1'. Refactor of UMRBA deliverables, summarized by county, and extended Statewide. Known issues yet to be resolved: -add data that has come in since March, including new years -add irrigation from agriculture estimate layer -2019 consumptive use column is missing, data exists it just got dropped somewhere in the workflow -Scientific notation is not avai

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3bbf58915f4742338be3bffbd53abf53
- Service: https://services9.arcgis.com/9NSsJKjbseNHCAQD/arcgis/rest/services/IDNR_WSP_Task3_6_DRAFT_WFL1/FeatureServer
- Layer: `UMRBA_data_ALL` (`esriGeometryPoint`)
- Owner: `iordach1_PRI`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
