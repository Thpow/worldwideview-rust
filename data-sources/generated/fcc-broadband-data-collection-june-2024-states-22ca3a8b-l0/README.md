# FCC Broadband Data Collection June 2024 — States

WorldWideView Rust data-source package for `arcgis.22ca3a8bb2ff.l0`.

ArcGIS FeatureServer layer 'States' from 'FCC Broadband Data Collection June 2024'. The Broadband Data Collection (BDC) shows fixed broadband availability for every Census Block and H3 Resolution-8 hexagonal area in the U.S. and outlying territories. This layer summarizes the June 2024 BDC data showing the number of served, underserved, and unserved Broadband Serviceable Locations (BSLs) by transmission technology in a given geogr

- ArcGIS item: https://www.arcgis.com/home/item.html?id=22ca3a8bb2ff46c1983fb45414157b08
- Service: https://services.arcgis.com/jIL9msH9OI208GCb/arcgis/rest/services/FCC_Broadband_Data_Collection_June_2022/FeatureServer
- Layer: `States` (`esriGeometryPolygon`)
- Owner: `jim_content`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
