# Open Street Map Charging Stations for North America — OSM NA Charging Stations

WorldWideView Rust data-source package for `arcgis.457f33054685.l0`.

ArcGIS FeatureServer layer 'OSM_NA_Charging_Stations' from 'OpenStreetMap Charging Stations for North America'. This feature layer provides access to OpenStreetMap charging station data for North America, which is updated frequently. Zoom in to large scales (e.g. 1:144k) to see the charging station features display. Click on feature for popup.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=457f330546854c9cb8c8782504daad8b
- Service: https://services6.arcgis.com/Do88DoK2xjTUCXd1/arcgis/rest/services/OpenStreetMap_Charging_Stations_for_North_America/FeatureServer
- Layer: `OSM_NA_Charging_Stations` (`esriGeometryPoint`)
- Owner: `smoore_osm`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
