# TxDOT 5-Year Statewide AADT Traffic Counts (Public) — TMB RPT SHORT AADT HIST

WorldWideView Rust data-source package for `arcgis.9963b424fc55.l0`.

ArcGIS FeatureServer layer 'TMB_RPT_SHORT_AADT_HIST' from 'TxDOT 5-Year Statewide AADT Traffic Counts (Public)'. Point layer of AADT traffic count data that includes current and historical AADT on local and county roads. 5 year traffic counts are collected by TxDOT TPP once every 5 years. This point layer contains the latest available AADT data for each TxDOT District.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9963b424fc554fea90787aadb44a3fba
- Service: https://services.arcgis.com/KTcxiTD9dsQw4r7Z/arcgis/rest/services/TxDOT_5_Year_Statewide_AADT_Traffic_Counts/FeatureServer
- Layer: `TMB_RPT_SHORT_AADT_HIST` (`esriGeometryPoint`)
- Owner: `TPP_TRAF_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
