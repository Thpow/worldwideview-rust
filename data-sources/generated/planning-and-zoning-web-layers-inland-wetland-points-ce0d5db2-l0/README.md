# Planning and Zoning Web Layers — Inland Wetland Points

WorldWideView Rust data-source package for `arcgis.ce0d5db2c031.l0`.

ArcGIS FeatureServer layer 'Inland Wetland Points' from 'Planning and Zoning Web Layers'. Planning and Zoning Web Layers used for the web application.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ce0d5db2c0314509989ea492dacba2b6
- Service: https://services5.arcgis.com/cmcEK45KcVMmaCd7/arcgis/rest/services/PlanningandZoningWebLayers/FeatureServer
- Layer: `Inland Wetland Points` (`esriGeometryPoint`)
- Owner: `gis@co.adams.wi.us`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
