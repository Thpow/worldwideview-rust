# County Boundary — CountyBndry

WorldWideView Rust data-source package for `arcgis.694bbce3069d.l0`.

ArcGIS FeatureServer layer 'CountyBndry' from 'County Boundary'. A line layer showing the King George County boundary.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=694bbce3069d48679834488e848c8ad1
- Service: https://services2.arcgis.com/S8zMJrpz61FbvL5t/arcgis/rest/services/CountyBndry/FeatureServer
- Layer: `CountyBndry` (`esriGeometryPolyline`)
- Owner: `KingGeorge`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
