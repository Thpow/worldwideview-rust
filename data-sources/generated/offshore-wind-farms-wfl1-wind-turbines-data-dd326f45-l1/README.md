# Offshore wind farms — wind turbines data

WorldWideView Rust data-source package for `arcgis.dd326f453fc4.l1`.

ArcGIS FeatureServer layer 'wind turbines data' from 'Offshore_wind_farms_WFL1'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dd326f453fc44b3d8c37d9b2715a3761
- Service: https://services7.arcgis.com/zX8NTiUjIKUVyth8/arcgis/rest/services/Offshore_wind_farms_WFL1/FeatureServer
- Layer: `wind turbines data` (`esriGeometryPoint`)
- Owner: `iasondchr_ntua_gis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
