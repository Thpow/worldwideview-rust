# NYC 2017 LiDAR Low Tide Shoreline

WorldWideView Rust data-source package for `arcgis.5948d36d50d3.l0`.

ArcGIS FeatureServer layer 'NYC_2017_LiDAR_Low_Tide_Shoreline' from 'Shoreline'. Provide support for high resolution terrain elevation data from the New York City Topobathymetric LiDAR dataset.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5948d36d50d3474dad1fe1282c6bc18f
- Service: https://services1.arcgis.com/toXrrFSpKBY8ezFk/arcgis/rest/services/Shoreline/FeatureServer
- Layer: `NYC_2017_LiDAR_Low_Tide_Shoreline` (`esriGeometryPolyline`)
- Owner: `mohammedrahman`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
