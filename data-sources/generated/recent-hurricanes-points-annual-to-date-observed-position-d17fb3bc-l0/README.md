# Recent Hurricanes Points (Annual to Date) — Observed Position

WorldWideView Rust data-source package for `arcgis.d17fb3bca950.l0`.

ArcGIS FeatureServer layer 'Observed Position' from ' Recent Hurricanes Points (Annual to Date)'. These points mark tropical cyclones that have occurred this year but are no longer active.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d17fb3bca9504167aa4115cbee9f05b8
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
