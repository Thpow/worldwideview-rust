# Vector Web — Vector Cases GIS

WorldWideView Rust data-source package for `arcgis.62b4bf8e9082.l56`.

ArcGIS FeatureServer layer 'Vector_Cases_GIS' from 'Vector Web_WFL1'. A web map displaying monthly treatments conducted by vector control agencies in Riverside County aggregated by census tracts as well as case counts of reported human cases of specific mosquito borne infectious diseases.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=62b4bf8e90824539a2e95d9ecda535b4
- Service: https://services1.arcgis.com/pWmBUdSlVpXStHU6/arcgis/rest/services/Vector_Web_WFL1/FeatureServer
- Layer: `Vector_Cases_GIS` (`esriGeometryPolygon`)
- Owner: `KMeconis@ruhealth.org_CountyofRiverside`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
