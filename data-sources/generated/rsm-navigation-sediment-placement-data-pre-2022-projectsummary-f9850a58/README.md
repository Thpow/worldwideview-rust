# RSM Navigation Sediment Placement Data (pre-2022) — Project Summary

WorldWideView Rust data-source package for `arcgis.f9850a58b12f.l0`.

ArcGIS FeatureServer layer 'ProjectSummary' from 'RSM_Navigation_Sediment_Placement_Data (pre-2022)'. Publicly releasable content from DIS that has been reviewed for accuracy from Districts (where noted). Dataset is in support of the RSM Navigation Sediment Placement database. Records in this database are pre-2022.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f9850a58b12f4ef79793229184ce5a3e
- Service: https://services7.arcgis.com/n1YM8pTrFmm7L4hs/arcgis/rest/services/RSM_Navigation_Sediment_Placement_Data/FeatureServer
- Layer: `ProjectSummary` (`esriGeometryPoint`)
- Owner: `usace_sam_rd3`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
