# Observed Track (Background) — Forecast Position

WorldWideView Rust data-source package for `arcgis.fe7d612a80d7.l0`.

ArcGIS FeatureServer layer 'Forecast Position' from 'Observed Track (Background)'. This line marks the path the tropical cyclone has already taken.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fe7d612a80d7416ea1b8880c1c1b06c6
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/Active_Hurricanes_v1/FeatureServer
- Layer: `Forecast Position` (`esriGeometryPoint`)
- Owner: `mm.atlas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
