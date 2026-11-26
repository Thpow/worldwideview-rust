# Recent Hurricanes, Cyclones and Typhoons — Observed Position

WorldWideView Rust data-source package for `arcgis.4eef8cea64b4.l0`.

ArcGIS FeatureServer layer 'Observed Position' from 'Recent Hurricanes, Cyclones and Typhoons'. This layer features tropical storm (hurricanes, typhoons, cyclones) tracks, positions, and observed wind swaths from the past hurricane season for the Atlantic, Pacific, and Indian Basins.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4eef8cea64b445b29bf503ed6a299a96
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/Recent_Hurricanes_v1/FeatureServer
- Layer: `Observed Position` (`esriGeometryPoint`)
- Owner: `jmk718_msstate`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
