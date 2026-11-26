# BTWG Data — Weather Station Climate USFS Aug2018

WorldWideView Rust data-source package for `arcgis.5582b122d8ae.l1`.

ArcGIS FeatureServer layer 'WeatherStation_Climate_USFS_Aug2018' from 'BTWG Data v1'. Bridger-Teton Working Group datasets.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5582b122d8ae4fc0b9b55c03ec7356ff
- Service: https://services7.arcgis.com/F4iYwOOvXLYhkPXF/arcgis/rest/services/BTWG_Data_v1/FeatureServer
- Layer: `WeatherStation_Climate_USFS_Aug2018` (`esriGeometryPoint`)
- Owner: `OA_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
