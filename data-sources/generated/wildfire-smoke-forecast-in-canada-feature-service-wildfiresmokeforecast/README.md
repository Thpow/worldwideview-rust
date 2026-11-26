# Wildfire Smoke Forecast in Canada - Feature Service — Wildfire Smoke Forecast Feature Service

WorldWideView Rust data-source package for `arcgis.c74dc0478970.l0`.

ArcGIS FeatureServer layer 'WildfireSmokeForecast_FeatureService' from 'Wildfire Smoke Forecast in Canada - Feature Service'. This layer displays forecasted wildfire smoke for the next 72 hours across Canada sourced from BlueSky Canada's FireSmoke Canada app updated every 6 hours.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c74dc04789704b178a1b7655b296527a
- Service: https://services.arcgis.com/wjcPoefzjpzCgffS/arcgis/rest/services/Wildfire_Smoke_Forecast_in_Canada_(Feature_Service)_-ServiceDefinition/FeatureServer
- Layer: `WildfireSmokeForecast_FeatureService` (`esriGeometryPolygon`)
- Owner: `EsriCanadaContent`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
