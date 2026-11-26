# Sdsfie Carlyle Lake QA — Structure, Point (Admin Building)

WorldWideView Rust data-source package for `arcgis.bcb20623cefd.l1`.

ArcGIS FeatureServer layer 'Structure, Point (Admin Building)' from 'SDSFIE Carlyle Lake QA'. Proof of Concept for Carlyle Lake GIS Data and SDSFIE 4.02

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bcb20623cefd4232a954febee0f97392
- Service: https://services6.arcgis.com/27cTpg5KhGu0zyjv/arcgis/rest/services/SDSFIE_Carlyle_Lake_QA/FeatureServer
- Layer: `Structure, Point (Admin Building)` (`esriGeometryPoint`)
- Owner: `USACE_MVS_HRM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
