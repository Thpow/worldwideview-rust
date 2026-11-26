# Current weather observations view — weather observations current fmi

WorldWideView Rust data-source package for `arcgis.b2a258cfc7d9.l0`.

ArcGIS FeatureServer layer 'weather_observations_current_fmi' from 'Current weather observations view'. Real time weather observations from weather stations. Data contains air temperature, wind speed, wind gust speed, wind direction, one hour precipitation amount and precipitation intensity.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b2a258cfc7d9489e987a9e5bb031d691
- Service: https://services.arcgis.com/4PuGhqdWG1FwH2Yk/arcgis/rest/services/Current_weather_observations_view/FeatureServer
- Layer: `weather_observations_current_fmi` (`esriGeometryPoint`)
- Owner: `suojanen_demo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
