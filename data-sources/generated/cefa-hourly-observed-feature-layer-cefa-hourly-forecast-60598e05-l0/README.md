# CEFA Hourly Observed — CEFA Hourly Forecast

WorldWideView Rust data-source package for `arcgis.60598e051fa7.l0`.

ArcGIS FeatureServer layer 'CEFA_Hourly_Forecast' from 'CEFA Hourly Observed Feature Layer'. A public view of the Climate, Environment and Fire Applications (CEFA) hourly observation index, distributed by the Desert Research Institute. This data shows the last day of observed fire danger data and is updated every 15 minutes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=60598e051fa7478aad72d836d854d039
- Service: https://services.arcgis.com/BLN4oKB0N1YSgvY8/arcgis/rest/services/CEFA_Hourly_Forecast_Public_View/FeatureServer
- Layer: `CEFA_Hourly_Forecast` (`esriGeometryPolygon`)
- Owner: `WFTIIC_DM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
