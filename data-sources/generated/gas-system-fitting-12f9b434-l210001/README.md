# Gas System — Fitting

WorldWideView Rust data-source package for `arcgis.12f9b434b9c0.l210001`.

ArcGIS FeatureServer layer 'Fitting' from 'Gas System'. Comprehensive gas infrastructure dataset covering pipelines, valves, meters, and related equipment with inspection and maintenance records for asset management.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=12f9b434b9c040efb5a592f090c581c7
- Service: https://services1.arcgis.com/K5uT7137eoCvGgwj/arcgis/rest/services/GasSystem_2a41b3293f244623bd761c7e73807341/FeatureServer
- Layer: `Fitting` (`esriGeometryPoint`)
- Owner: `DemoAdmin.bce`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
