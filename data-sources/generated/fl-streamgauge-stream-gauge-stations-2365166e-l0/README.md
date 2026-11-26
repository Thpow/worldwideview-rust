# FL streamgauge — stream gauge stations

WorldWideView Rust data-source package for `arcgis.2365166eafa1.l0`.

ArcGIS FeatureServer layer 'stream_gauge_stations' from 'FL_streamgauge'. Florida Stream Gauge Stations

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2365166eafa1425181efb4764f3e2a92
- Service: https://services.arcgis.com/eoP5lsTDzcIUyaQZ/arcgis/rest/services/FL_streamgauge/FeatureServer
- Layer: `stream_gauge_stations` (`esriGeometryPoint`)
- Owner: `tonguecutsparrow`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
