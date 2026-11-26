# Forecast Position Points — Forecast Position

WorldWideView Rust data-source package for `arcgis.fef512ad6b3c.l0`.

ArcGIS FeatureServer layer 'Forecast Position' from 'Forecast Position Points'. These points mark the locations where the NHC predict the tropical cyclone will be at 12, 24, 36, 48, 72, 96, and 120 hours in the future.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fef512ad6b3c47609f9d6a2ac910d3f6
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
