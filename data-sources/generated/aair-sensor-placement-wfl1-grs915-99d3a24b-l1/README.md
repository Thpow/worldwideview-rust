# AAIR Sensor Placement — Grs915

WorldWideView Rust data-source package for `arcgis.99d3a24b0f14.l1`.

ArcGIS FeatureServer layer 'GRS915' from 'AAIR Sensor Placement_WFL1'. Feature layer covering Michigan for the Detroit AAIR Drone Dome project.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=99d3a24b0f144744a48b99d3c914c014
- Service: https://services5.arcgis.com/DzCDf9ACTMZgB0Wd/arcgis/rest/services/AAIR_Sensor_Placement_WFL1/FeatureServer
- Layer: `GRS915` (`esriGeometryPolygon`)
- Owner: `jacob.hogue_ASL_PROD`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
