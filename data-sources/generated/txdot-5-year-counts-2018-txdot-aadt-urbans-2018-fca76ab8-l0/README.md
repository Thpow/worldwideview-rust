# TxDOT 5-Year Counts 2018 — TxDOT AADT Urbans 2018

WorldWideView Rust data-source package for `arcgis.fca76ab8ab20.l0`.

ArcGIS FeatureServer layer 'TxDOT_AADT_Urbans_2018' from 'TxDOT 5-Year Counts 2018'. Point layer of AADT traffic count data on local and county roads. 5 year traffic counts are collected by TxDOT TPP once every 5 years. This point layer contains the AADT data for TxDOT Districts that were collected in this year's cycle.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fca76ab8ab204b0f9c70913a1a85f731
- Service: https://services.arcgis.com/KTcxiTD9dsQw4r7Z/arcgis/rest/services/TxDOT_AADT_Urbans_2018/FeatureServer
- Layer: `TxDOT_AADT_Urbans_2018` (`esriGeometryPoint`)
- Owner: `TPP_TRAF_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
