# Environment Canada Weather Conditions - Original — Environment Canada Weather Conditions

WorldWideView Rust data-source package for `arcgis.b2c9a7ff6fc9.l0`.

ArcGIS FeatureServer layer 'EnvironmentCanadaWeatherConditions' from 'Environment Canada Weather Conditions - Original'. This service displays current weather conditions and forecast for 842 weather stations across Canada, updated every hour.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b2c9a7ff6fc9426abd39f16ea463170c
- Service: https://services.arcgis.com/wjcPoefzjpzCgffS/arcgis/rest/services/Environment_Canada_Weather_Conditions/FeatureServer
- Layer: `EnvironmentCanadaWeatherConditions` (`esriGeometryPoint`)
- Owner: `EsriCanadaContent`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
