# Network — Termination

WorldWideView Rust data-source package for `arcgis.91cb6a275b4d.l0`.

ArcGIS FeatureServer layer 'Termination' from 'Network'. Map layers that represent the fiber network

- ArcGIS item: https://www.arcgis.com/home/item.html?id=91cb6a275b4d4e75bb0285d9c0194f64
- Service: https://services7.arcgis.com/mbo4CkTxRxNUaNGx/arcgis/rest/services/Network/FeatureServer
- Layer: `Termination` (`esriGeometryPoint`)
- Owner: `UtilitySolutionsTryItLive`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
