# Agency Data 2022 — PMJM Trap Results (USFWS 2021)

WorldWideView Rust data-source package for `arcgis.abd139e03d7c.l25`.

ArcGIS FeatureServer layer 'PMJM Trap Results (USFWS 2021)' from 'Agency Data 2022'. CPW, USFWS, USGS, FEMA, COGCC, and other agency data. This data includes the updated CPW HPH layers from January 2022. The three COGCC HPH layers are from 2021 - the 2022 updates are pending.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=abd139e03d7c4f05bc09e12ac98c2012
- Service: https://services7.arcgis.com/hM64JlcTb9I6RENl/arcgis/rest/services/Agency_Data_2022/FeatureServer
- Layer: `PMJM Trap Results (USFWS 2021)` (`esriGeometryPoint`)
- Owner: `rbeam_rpgres`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
