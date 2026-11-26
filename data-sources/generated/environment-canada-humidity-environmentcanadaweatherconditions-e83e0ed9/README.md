# Environment Canada Humidity — Environment Canada Weather Conditions

WorldWideView Rust data-source package for `arcgis.e83e0ed91ea1.l0`.

ArcGIS FeatureServer layer 'EnvironmentCanadaWeatherConditions' from 'Environment Canada Humidity'. This service displays humidity levels derived from Environment Canada's weather conditions layer in the Living Atlas for 842 weather stations updated every hour.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e83e0ed91ea14e83980dcd36ab9b5d4f
- Service: https://services.arcgis.com/wjcPoefzjpzCgffS/arcgis/rest/services/Environment_Canada_Humidity/FeatureServer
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
