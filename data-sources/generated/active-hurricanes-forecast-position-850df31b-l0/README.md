# Active Hurricanes — Forecast Position

WorldWideView Rust data-source package for `arcgis.850df31b9420.l0`.

ArcGIS FeatureServer layer 'Forecast Position' from 'Active Hurricanes'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=850df31b94204fe88f5f77f9aa8290ed
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/Active_Hurricanes_v1/FeatureServer
- Layer: `Forecast Position` (`esriGeometryPoint`)
- Owner: `tdwyer_OCPAFL`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
