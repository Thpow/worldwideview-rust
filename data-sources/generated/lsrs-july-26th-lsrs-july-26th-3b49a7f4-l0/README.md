# LSRs July 26th

WorldWideView Rust data-source package for `arcgis.3b49a7f4f011.l0`.

ArcGIS FeatureServer layer 'LSRs_July_26th' from 'LSRs July 26th'. Local Storm Reports (LSRs) from the July 26th, 2022 Flash Flooding event in St. Louis, MO.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3b49a7f4f01144b09453a0c199f3730f
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/LSRs_July_26th/FeatureServer
- Layer: `LSRs_July_26th` (`esriGeometryPoint`)
- Owner: `NWS.LSX_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
