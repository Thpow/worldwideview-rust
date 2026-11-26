# Forecast Track (Background) — Forecast Position

WorldWideView Rust data-source package for `arcgis.3604ca182afa.l0`.

ArcGIS FeatureServer layer 'Forecast Position' from 'Forecast Track (Background)'. This is the line that connects the forecast points and marks the expected path of the hurricane.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3604ca182afa4f06a99c54c5896c0259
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
