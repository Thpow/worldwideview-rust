# PrePlans — Hazard

WorldWideView Rust data-source package for `arcgis.28711801272b.l0`.

ArcGIS FeatureServer layer 'Hazard' from 'PrePlans'. Layer than include department PrePlans

- ArcGIS item: https://www.arcgis.com/home/item.html?id=28711801272b49448b6f4bff7fddc8eb
- Service: https://services.arcgis.com/hNKc1r3SBL6SVC6I/arcgis/rest/services/PrePlans/FeatureServer
- Layer: `Hazard` (`esriGeometryPoint`)
- Owner: `michael.stroud`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
