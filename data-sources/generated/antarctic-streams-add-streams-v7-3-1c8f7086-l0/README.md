# Antarctic Streams — add streams

WorldWideView Rust data-source package for `arcgis.1c8f7086da29.l0`.

ArcGIS FeatureServer layer 'add_streams_v7.3' from 'Antarctic Streams'. A very incomplete dataset of streams in Antarctica. Data mainly cover Byers Peninsula, Deception Island, James Ross and Seymour islands, Fossil Bluff and some areas of the Transantarctic Mountains.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1c8f7086da294ab38abb1857e89435b2
- Service: https://services7.arcgis.com/tPxy1hrFDhJfZ0Mf/arcgis/rest/services/Antarctic_Streams/FeatureServer
- Layer: `add_streams_v7.3` (`esriGeometryPolyline`)
- Owner: `BritishAntarcticSurvey`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
