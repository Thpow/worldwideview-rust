# BFS Fire May 2017 — Fire 2017

WorldWideView Rust data-source package for `arcgis.e750f40c7c97.l0`.

ArcGIS FeatureServer layer 'Fire 2017' from 'BFS Fire May 2017'. Fire perimeter digitized by Jack Halsey from 2017 May Drone Capture by Warren Roberts 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e750f40c7c97401aa6f1eb4e48ed134c
- Service: https://services.arcgis.com/hVnyNvwbpFFPDV5j/arcgis/rest/services/BFSFireMay2017/FeatureServer
- Layer: `Fire 2017` (`esriGeometryPolygon`)
- Owner: `claremontcolleges`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
