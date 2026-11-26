# DeepSeaMap2 — Sponge Observations

WorldWideView Rust data-source package for `arcgis.36251bfc693f.l0`.

ArcGIS FeatureServer layer 'SpongeObservations' from 'DeepSeaMap2_WFL1'. This is the second DeepSea Coral Map

- ArcGIS item: https://www.arcgis.com/home/item.html?id=36251bfc693f4ac8b3ddfcdd2f16ea11
- Service: https://services5.arcgis.com/FDIcdEEqy1cBDX8N/arcgis/rest/services/DeepSeaMap2_WFL1/FeatureServer
- Layer: `SpongeObservations` (`esriGeometryPoint`)
- Owner: `nathan.shapiro454_CSUCIGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
