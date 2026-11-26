# Active Hurricanes, Cyclones and Typhoons - Forecast Position (zmatheson prodtesting)

WorldWideView Rust data-source package for `arcgis.f70a09113887.l0`.

ArcGIS FeatureServer layer 'Forecast Position' from 'Active Hurricanes, Cyclones and Typhoons - Forecast Position - copy'. This layer describes the observed path, forecast track, and intensity of tropical cyclone activity (hurricanes, typhoons, cyclones) from the National Hurricane Center (NHC) and Joint Typhoon Warning Center (JTWC).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f70a09113887460989a270b7cb533727
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/Active_Hurricanes_v1/FeatureServer
- Layer: `Forecast Position` (`esriGeometryPoint`)
- Owner: `zmatheson_prodtesting`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
