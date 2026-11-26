# Indiana Tornadoes

WorldWideView Rust data-source package for `arcgis.509a8ca8d85a.l0`.

ArcGIS FeatureServer layer 'Indiana Tornadoes' from 'Tornadoes'. Tornado tracks verified by NOAA's Storm Prediction Center (SPC). 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=509a8ca8d85a43dfb2b0374f754a12b3
- Service: https://services2.arcgis.com/DXfJ1UFKElRbbqT4/arcgis/rest/services/Tornadoes/FeatureServer
- Layer: `Indiana Tornadoes` (`esriGeometryPolyline`)
- Owner: `amoore_ingov`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
