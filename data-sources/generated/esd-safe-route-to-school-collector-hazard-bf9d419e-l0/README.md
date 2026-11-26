# ESD Safe Route to School Collector — Hazard

WorldWideView Rust data-source package for `arcgis.bf9d419e94b7.l0`.

ArcGIS FeatureServer layer 'Hazard' from 'ESD Safe Route to School Collector'. The purpose of this collector is to assess the safety, walkability and bikeability of the routes used by students in Erie School District

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bf9d419e94b741d9a31a20520f689b70
- Service: https://services5.arcgis.com/yJIzOba1Y8CkuPt9/arcgis/rest/services/ESD_Safe_Route_to_School_Collector/FeatureServer
- Layer: `Hazard` (`esriGeometryPoint`)
- Owner: `magno001`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
