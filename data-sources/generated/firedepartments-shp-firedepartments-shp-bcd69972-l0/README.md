# Fire Departments shp

WorldWideView Rust data-source package for `arcgis.bcd69972b129.l0`.

ArcGIS FeatureServer layer 'FireDepartments_shp' from 'FireDepartments_shp'. Dataset prepared for Wyoming County Emergency Services to inventory infrastructure and assess damages in the event of a natural disaster.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bcd69972b1294a26b546f3c0a92fb455
- Service: https://services3.arcgis.com/Sq7KUOgahdDkqoAp/arcgis/rest/services/FireDepartments_shp/FeatureServer
- Layer: `FireDepartments_shp` (`esriGeometryPoint`)
- Owner: `jcraigmile_wyco`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
