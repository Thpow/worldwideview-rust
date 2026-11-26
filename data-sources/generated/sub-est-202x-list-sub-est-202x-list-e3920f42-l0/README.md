# sub est 202x list

WorldWideView Rust data-source package for `arcgis.e3920f4203ec.l0`.

ArcGIS FeatureServer layer 'sub_est_202x_list' from 'sub_est_202x_list'. This features layer was created to populate the main navigation on the Tennessee State Data Center's Municipal and Subcounty Population Estimates dashboard. It contains feature for each incorporated area boundary and the balance of the unincorporated areas for each county. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e3920f4203ec465e8a0b18fb6274e30b
- Service: https://services1.arcgis.com/HLC8bAygObK4fhPW/arcgis/rest/services/sub_est_202x_list1/FeatureServer
- Layer: `sub_est_202x_list` (`esriGeometryPolygon`)
- Owner: `tkuhn_myUTK`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
