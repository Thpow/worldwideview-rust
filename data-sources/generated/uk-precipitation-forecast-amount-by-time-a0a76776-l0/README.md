# UK Precipitation Forecast — Amount by Time

WorldWideView Rust data-source package for `arcgis.a0a76776e867.l0`.

ArcGIS FeatureServer layer 'Amount by Time' from 'UK Precipitation Forecast'. UK Precipitation Forecast for the next 72 hours, uses data derived from the NOAA 0.25 Degree Hourly GFS Forecast. This weather forecast is a great way to get regularly updated precipitation data in your maps and apps.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a0a76776e8674eb8bf1e48f7938fa500
- Service: https://services.arcgis.com/qHLhLQrcvEnxjtPr/arcgis/rest/services/UK_Weather_Service_Precipitation_Forecast/FeatureServer
- Layer: `Amount by Time` (`esriGeometryPolygon`)
- Owner: `EsriUKContent`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
