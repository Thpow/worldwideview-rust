# Weather Station — Weather Station Location

WorldWideView Rust data-source package for `arcgis.ca13341b1a53.l0`.

ArcGIS FeatureServer layer 'WeatherStationLocation' from 'Weather Station'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ca13341b1a53425c9cbf517502f5ed24
- Service: https://services.arcgis.com/41TSzUbTxELRIXMD/arcgis/rest/services/Weather_Station/FeatureServer
- Layer: `WeatherStationLocation` (`esriGeometryPoint`)
- Owner: `steve.mulberry@nv5.com`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
