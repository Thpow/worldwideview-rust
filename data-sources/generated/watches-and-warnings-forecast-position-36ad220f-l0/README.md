# Watches and Warnings — Forecast Position (mm.atlas)

WorldWideView Rust data-source package for `arcgis.36ad220fa364.l0`.

ArcGIS FeatureServer layer 'Forecast Position' from 'Watches and Warnings'. Storm watches or warnings depend on the strength and distance from the location of the forecasted event. Watches indicate an increased risk for severe weather, while a warning means you should immediately move to a safe space.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=36ad220fa3644b4899851714e8a0a1a7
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
