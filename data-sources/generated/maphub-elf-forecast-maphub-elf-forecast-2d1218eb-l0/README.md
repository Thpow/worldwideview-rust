# MapHub ELF Forecast

WorldWideView Rust data-source package for `arcgis.2d1218eba82b.l0`.

ArcGIS FeatureServer layer 'MapHub_ELF_Forecast' from 'MapHub_ELF_Forecast'. ELF Model 30-Day Low Streamflow Forecast. The Extrapolating Low Flow (ELF) Model is an empirical mathematical model for estimating a 30-day stream flow forecast during the summer low flow season

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2d1218eba82b4dbf85a009d1b119abe0
- Service: https://services6.arcgis.com/ubm4tcTYICKBpist/arcgis/rest/services/MapHub_ELF_Forecast/FeatureServer
- Layer: `MapHub_ELF_Forecast` (`esriGeometryPoint`)
- Owner: `EM.RFC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
