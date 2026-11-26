# Manitoba Regional Health Authorities — RHAs

WorldWideView Rust data-source package for `arcgis.f73a8ed3aa6d.l0`.

ArcGIS FeatureServer layer 'RHAs' from 'Manitoba Regional Health Authorities'. RHAs/Health Regions are geographic areas which are used to define populations and catchment areas for the administration and delivery of health services. This file provides RHA boundaries for cartographic and analytical purposes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f73a8ed3aa6d4d02b5d1ae259fbe33b5
- Service: https://services.arcgis.com/mMUesHYPkXjaFGfS/arcgis/rest/services/Manitoba_Regional_Health_Authorities/FeatureServer
- Layer: `RHAs` (`esriGeometryPolygon`)
- Owner: `Manitoba_Government`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
