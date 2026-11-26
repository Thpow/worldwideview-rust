# Lake Tahoe Water Trail and Access Points — Campgrounds

WorldWideView Rust data-source package for `arcgis.04d837b8f8f3.l1`.

ArcGIS FeatureServer layer 'Campgrounds' from 'Lake Tahoe Water Trail and Access Points'. This service provides detailed spatial data on Lake Tahoe's water trails, campgrounds, and public launch and landing sites to support outdoor recreation and planning. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=04d837b8f8f340b8a236c980c14efeb9
- Service: https://services5.arcgis.com/fXXSUzHD5JjcOt1v/arcgis/rest/services/LakeTahoeWaterTrail_gdb/FeatureServer
- Layer: `Campgrounds` (`esriGeometryPoint`)
- Owner: `amydalayna`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
