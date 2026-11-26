# Winter Weather Response Civic — Fire Stations

WorldWideView Rust data-source package for `arcgis.7f62d80e1380.l0`.

ArcGIS FeatureServer layer 'Fire Stations' from 'WinterWeatherResponse_Civic'. Map service of civic layers for the Winter Weather Response app in AGOL.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7f62d80e138049eaaef241332007c720
- Service: https://services.arcgis.com/ZOyb2t4B0UYuYNYH/arcgis/rest/services/StormResponse_Civic/FeatureServer
- Layer: `Fire Stations` (`esriGeometryPoint`)
- Owner: `WinterWeather_SeattleCityGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
