# Snow Priority Roads Public — Snow Priority Roads

WorldWideView Rust data-source package for `arcgis.32350639f36c.l0`.

ArcGIS FeatureServer layer 'SnowPriorityRoads' from 'Snow Priority Roads Public'. This feature class is intended to show county maintained roads and selected roadlog data and aid in navigating the county. This feature class does not show accurate rights of way or center lines of right of way.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=32350639f36c43cea192cf8e7bfb7a61
- Service: https://services1.arcgis.com/6jEyBm2OMIBxuM1E/arcgis/rest/services/Snow_Priority_Roads_Public/FeatureServer
- Layer: `SnowPriorityRoads` (`esriGeometryPolyline`)
- Owner: `WhatcomGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
