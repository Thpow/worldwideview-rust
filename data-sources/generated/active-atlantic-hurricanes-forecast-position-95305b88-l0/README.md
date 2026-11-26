# Active Atlantic Hurricanes — Forecast Position

WorldWideView Rust data-source package for `arcgis.95305b88df52.l0`.

ArcGIS FeatureServer layer 'Forecast Position' from 'Active Atlantic Hurricanes'. This item is based off ESRI's Active Hurricanes, Cyclones, & Typhoons service, which updates every 15 minutes based on the latest storm information from the NHC. The purpose of this item is to have alternative symbology for use with DEP emergency response apps. It is also filtered down to only include the Atlantic storm basin.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=95305b88df524801a0883a7b00d7bbb7
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/Active_Hurricanes_v1/FeatureServer
- Layer: `Forecast Position` (`esriGeometryPoint`)
- Owner: `FDEPAGO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
