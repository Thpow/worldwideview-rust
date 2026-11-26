# PRISM Precip WRIA1

WorldWideView Rust data-source package for `arcgis.ce1310ef1a4a.l0`.

ArcGIS FeatureServer layer 'PRISM_Precip_WRIA1' from 'Precipitation 1991 to 2020'. Monthly 30-year "normal" dataset covering the conterminous U.S., averaged over the climatological period 1991-2020. Contains spatially gridded average annual precipitation at 800m grid cell resolution. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ce1310ef1a4a48b982028e99db0dafb1
- Service: https://services1.arcgis.com/6jEyBm2OMIBxuM1E/arcgis/rest/services/Precipitation_1991_to_2020_Public/FeatureServer
- Layer: `PRISM_Precip_WRIA1` (`esriGeometryPolygon`)
- Owner: `WhatcomGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
