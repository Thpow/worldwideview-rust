# TerraGen PUC Tracking — Substations

WorldWideView Rust data-source package for `arcgis.1502b2e22b4e.l6`.

ArcGIS FeatureServer layer 'Substations' from 'TerraGen PUC Tracking'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1502b2e22b4e4d87aac8bd910eb956a6
- Service: https://services9.arcgis.com/eM2VFchGNirwcqj6/arcgis/rest/services/TerraGen_PUC_Tracking/FeatureServer
- Layer: `Substations` (`esriGeometryPoint`)
- Owner: `grey.johnson`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
