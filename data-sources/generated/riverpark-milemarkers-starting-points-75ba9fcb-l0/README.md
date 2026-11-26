# RiverPark MileMarkers — Starting Points

WorldWideView Rust data-source package for `arcgis.75ba9fcb1d89.l0`.

ArcGIS FeatureServer layer 'Starting Points' from 'RiverPark_MileMarkers'. Mile / Half Mile / Quarter Mile Markers for RiverPaths (Loop)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=75ba9fcb1d8945d69ecabaaa291acb50
- Service: https://services2.arcgis.com/UTBp78iglGpbqp1B/arcgis/rest/services/RiverPark_MileMarkers/FeatureServer
- Layer: `Starting Points` (`esriGeometryPoint`)
- Owner: `AGONRPRpblsh`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
