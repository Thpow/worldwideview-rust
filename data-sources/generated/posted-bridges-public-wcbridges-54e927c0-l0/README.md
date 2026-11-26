# Posted Bridges Public — WCBridges

WorldWideView Rust data-source package for `arcgis.54e927c03fad.l0`.

ArcGIS FeatureServer layer 'WCBridges' from 'Posted Bridges Public'. This dataset contains bridge structures, including all posted (weight restricted), that Whatcom County inspects and maintains.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=54e927c03fad476e96153d68e6cf63de
- Service: https://services1.arcgis.com/6jEyBm2OMIBxuM1E/arcgis/rest/services/Posted_Bridges_Public/FeatureServer
- Layer: `WCBridges` (`esriGeometryPoint`)
- Owner: `WhatcomGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
