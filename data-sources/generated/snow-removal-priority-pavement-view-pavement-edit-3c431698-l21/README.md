# Snow Removal Priority Pavement View — Pavement Edit

WorldWideView Rust data-source package for `arcgis.3c4316982fdf.l21`.

ArcGIS FeatureServer layer 'Pavement_Edit' from 'Snow Removal Priority Pavement View'. Roadway pavement view for Dublin, Ohio that supports snow removal prioritization and pavement management. It includes route, maintenance, and roadway condition attributes for local transportation operations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3c4316982fdf48f5bdee6d0a4c67bb9e
- Service: https://services1.arcgis.com/NqY8dnPSEdMJhuRw/arcgis/rest/services/Snow_Removal_Priority_(Pavement_View)/FeatureServer
- Layer: `Pavement_Edit` (`esriGeometryPolyline`)
- Owner: `rjtaylor@dublin.oh.us_DublinOhio`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
