# Traffic Cameras — Weather stations

WorldWideView Rust data-source package for `arcgis.15e57299bcd7.l0`.

ArcGIS FeatureServer layer 'Weather_stations' from 'Traffic Cameras'. Nationwide Traffic Cameras. The traffic cameras are operated by the National Roads Authority.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=15e57299bcd740c0b107be610d99a9ab
- Service: https://services2.arcgis.com/WRtfelnPg3R7bCEW/arcgis/rest/services/TrafficCameras/FeatureServer
- Layer: `Weather_stations` (`esriGeometryPoint`)
- Owner: `DonegalGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
