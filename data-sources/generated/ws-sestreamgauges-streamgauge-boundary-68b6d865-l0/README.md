# WS S Estream Gauges — streamgauge boundary

WorldWideView Rust data-source package for `arcgis.68b6d86524be.l0`.

ArcGIS FeatureServer layer 'streamgauge_boundary' from 'WS_SEstreamGauges'. Southeastern selection of stream gauges ranging around study area.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=68b6d86524be4675881a4fa7b093af4b
- Service: https://services.arcgis.com/eoP5lsTDzcIUyaQZ/arcgis/rest/services/WS_SEstreamGauges/FeatureServer
- Layer: `streamgauge_boundary` (`esriGeometryPoint`)
- Owner: `baw32@students.uwf.edu`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
