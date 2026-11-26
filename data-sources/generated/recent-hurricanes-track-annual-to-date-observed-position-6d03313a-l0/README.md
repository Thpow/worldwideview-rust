# Recent Hurricanes Track (Annual to Date) — Observed Position

WorldWideView Rust data-source package for `arcgis.6d03313a7536.l0`.

ArcGIS FeatureServer layer 'Observed Position' from 'Recent Hurricanes Track (Annual to Date)'. These tracks mark tropical cyclones that have occurred this year but are no longer active.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6d03313a75364ded960ec5b47d6f988c
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/Recent_Hurricanes_v1/FeatureServer
- Layer: `Observed Position` (`esriGeometryPoint`)
- Owner: `mm.atlas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
