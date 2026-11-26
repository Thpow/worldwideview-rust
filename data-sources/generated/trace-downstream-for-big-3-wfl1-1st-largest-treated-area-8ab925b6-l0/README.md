# Trace Downstream for Big 3 — 1st Largest Treated Area

WorldWideView Rust data-source package for `arcgis.8ab925b61c88.l0`.

ArcGIS FeatureServer layer '1st Largest Treated Area' from 'Trace Downstream for Big 3_WFL1'. Biggest 3 pesticide users (by township) that were found using 2018 pesticide use data from CDPR in the Smith River watershed, were selected for the Trace Downstream tool to see where the largest amounts of pesticides were flowing in the watershed. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8ab925b61c8847beb1e82098fc23bde6
- Service: https://services5.arcgis.com/wXYNaciObHUosEnt/arcgis/rest/services/Trace_Downstream_for_Big_3_WFL1/FeatureServer
- Layer: `1st Largest Treated Area` (`esriGeometryPoint`)
- Owner: `mriddle01`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
