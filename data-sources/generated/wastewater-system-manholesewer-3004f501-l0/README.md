# Wastewater System — Manhole Sewer

WorldWideView Rust data-source package for `arcgis.3004f501b660.l0`.

ArcGIS FeatureServer layer 'ManholeSewer' from 'Wastewater System'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3004f501b660483783b2498c6920dde7
- Service: https://services2.arcgis.com/myRUAsa84ahaMBXL/arcgis/rest/services/Wastewater_System/FeatureServer
- Layer: `ManholeSewer` (`esriGeometryPoint`)
- Owner: `porttownsend`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
