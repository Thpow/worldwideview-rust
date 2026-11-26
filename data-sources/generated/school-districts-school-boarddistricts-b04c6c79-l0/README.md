# School Districts — School Board Districts

WorldWideView Rust data-source package for `arcgis.b04c6c793ebb.l0`.

ArcGIS FeatureServer layer 'School_BoardDistricts' from 'School Districts'. Polygons representing School Districts of Grant County, Washington.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b04c6c793ebb4d8d9b95adef4594abb0
- Service: https://services2.arcgis.com/hQZvdtFxRzJpMtdS/arcgis/rest/services/School_Districts/FeatureServer
- Layer: `School_BoardDistricts` (`esriGeometryPolygon`)
- Owner: `Admin_GrantCoWA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
