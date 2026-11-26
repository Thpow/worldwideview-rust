# Hurricane Evacuation Zone — Hurricane Evac Zone

WorldWideView Rust data-source package for `arcgis.cb44c8fd3547.l0`.

ArcGIS FeatureServer layer 'HurricaneEvacZone' from 'Hurricane Evacuation Zone'. Polygon feature class of Storm Surge Planning Zone within Miami-Dade County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cb44c8fd35474a9d8b8ec35eda9ee40f
- Service: https://services.arcgis.com/8Pc9XBTAsYuxx9Ny/arcgis/rest/services/HurricaneEvacZone_gdb/FeatureServer
- Layer: `HurricaneEvacZone` (`esriGeometryPolygon`)
- Owner: `MDPublisher`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
