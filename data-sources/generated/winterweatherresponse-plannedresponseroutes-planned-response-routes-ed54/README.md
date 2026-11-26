# WinterWeatherResponse_PlannedResponseRoutes: Planned Response Routes

WorldWideView Rust data-source package for `arcgis.ed549e151ecb.l0`.

ArcGIS FeatureServer layer 'Planned Response Routes' from 'WinterWeatherResponse_PlannedResponseRoutes'. Map service of planned response routes (snow/ice) for the Winter Weather Response app in AGOL.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ed549e151ecb44f58a808fc1be5bc1f5
- Service: https://services.arcgis.com/ZOyb2t4B0UYuYNYH/arcgis/rest/services/StormResponse_PlannedResponseRoutes/FeatureServer
- Layer: `Planned Response Routes` (`esriGeometryPolyline`)
- Owner: `WinterWeather_SeattleCityGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
