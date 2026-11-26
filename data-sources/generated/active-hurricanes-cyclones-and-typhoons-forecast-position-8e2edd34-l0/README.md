# Active Hurricanes, Cyclones and Typhoons — Forecast Position (jmk718 msstate)

WorldWideView Rust data-source package for `arcgis.8e2edd340c2f.l0`.

ArcGIS FeatureServer layer 'Forecast Position' from 'Active Hurricanes, Cyclones and Typhoons'. This layer describes the observed path, forecast track, and intensity of tropical cyclone activity (hurricanes, typhoons, cyclones) from the National Hurricane Center (NHC) and Joint Typhoon Warning Center (JTWC).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8e2edd340c2f4918ae9482bac8f5c49a
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/Active_Hurricanes_v1/FeatureServer
- Layer: `Forecast Position` (`esriGeometryPoint`)
- Owner: `jmk718_msstate`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
