# Red River Floods — Weather Stations

WorldWideView Rust data-source package for `arcgis.6f0b30b6ac99.l0`.

ArcGIS FeatureServer layer 'WeatherStations' from 'RedRiverFloods_WFL1'. This map displays various geographic layers, including the Manitoba Floods, Weather Stations, and Watershed Districts. It also features historical flood extents from the Red River in 1997, 2009, and 2011, overlaid on World Topographic and Hillshade maps. The map provides a comprehensive view of flood events and watershed boundaries in Manitoba.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6f0b30b6ac994fd5b8217b6f22a6993e
- Service: https://services6.arcgis.com/HQUud09zgy3Asw9X/arcgis/rest/services/RedRiverFloods_WFL1/FeatureServer
- Layer: `WeatherStations` (`esriGeometryPoint`)
- Owner: `keshavam_UnivMB`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
