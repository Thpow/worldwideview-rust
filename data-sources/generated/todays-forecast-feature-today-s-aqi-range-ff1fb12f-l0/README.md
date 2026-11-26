# Todays Forecast Feature — Today's AQI range

WorldWideView Rust data-source package for `arcgis.ff1fb12f1520.l0`.

ArcGIS FeatureServer layer 'Today's AQI range' from 'Todays Forecast Feature'. Today’s Air Quality Forecast Feature. Color-coded map of today’s air quality forecast, available daily at about noon. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ff1fb12f15204c35a33b2c379fd8e84f
- Service: https://services2.arcgis.com/I4NVzmfP3kyPvlVg/arcgis/rest/services/TodaysForecast_prod/FeatureServer
- Layer: `Today's AQI range` (`esriGeometryPolygon`)
- Owner: `jliaqmd`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
