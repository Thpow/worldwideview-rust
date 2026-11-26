# Core Data Non WMS — Ports

WorldWideView Rust data-source package for `arcgis.1894d3d85d80.l138`.

ArcGIS FeatureServer layer 'Ports' from 'Core Data Non WMS'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1894d3d85d804a13a4b337270eb3afe9
- Service: https://services-eu1.arcgis.com/0zuv5ZFEncBv7NQQ/arcgis/rest/services/Core_Data_Non_WMS/FeatureServer
- Layer: `Ports` (`esriGeometryPoint`)
- Owner: `BlakemanB_GoBe`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
