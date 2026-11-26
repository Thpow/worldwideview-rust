# EMS POI — Fire Department Locations

WorldWideView Rust data-source package for `arcgis.11c476baa5bc.l1`.

ArcGIS FeatureServer layer 'FireDepartmentLocations' from 'EMS POI'. Feature layer for Seneca Technologies (Pace, Florida), AirHub Portal Stage.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=11c476baa5bc4aab95d5c19375caf6ab
- Service: https://services5.arcgis.com/DzCDf9ACTMZgB0Wd/arcgis/rest/services/mygeodata/FeatureServer
- Layer: `FireDepartmentLocations` (`esriGeometryPoint`)
- Owner: `jacob.hogue_ASL_PROD`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
