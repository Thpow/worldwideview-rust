# Pavement: Pavement

WorldWideView Rust data-source package for `arcgis.4063bd92f2d4.l21`.

ArcGIS FeatureServer layer 'Pavement' from 'Pavement'. Pavement management and street inventory data for Dublin, Ohio, supporting roadway maintenance, inspection, and capital planning.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4063bd92f2d44b0788f8c9df3c1864ee
- Service: https://services1.arcgis.com/NqY8dnPSEdMJhuRw/arcgis/rest/services/Pavement/FeatureServer
- Layer: `Pavement` (`esriGeometryPolyline`)
- Owner: `rjtaylor@dublin.oh.us_DublinOhio`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
