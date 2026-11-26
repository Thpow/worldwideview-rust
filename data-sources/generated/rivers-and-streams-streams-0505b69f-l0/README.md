# Rivers and Streams: Streams

WorldWideView Rust data-source package for `arcgis.0505b69fa160.l0`.

ArcGIS FeatureServer layer 'Streams' from 'Rivers and Streams'. Waterlines include River and Stream that represent flow lines and cartographic features such as stream centerlines and river banks. This feature class is used for GIS Mapping and Web Applications.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0505b69fa160407e925ce9b8208c3d6a
- Service: https://services2.arcgis.com/StQaZGYzUARPnrpL/arcgis/rest/services/River_and_Streams/FeatureServer
- Layer: `Streams` (`esriGeometryPolyline`)
- Owner: `Layer_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
