# Steelhead Abundance 0124

WorldWideView Rust data-source package for `arcgis.3fe32ac35ee3.l0`.

ArcGIS FeatureServer layer 'Steelhead_Abundance_0124' from 'Steelhead Abundance 0124'. This steelhead shapefile is a component of the CalFish Abundance Database. Linear and point features in the database depict the data collection sites associated with fisheries information that is currently contained in the CalFish Abundance Database. This shapefile is not meant to reflect fish distribution.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3fe32ac35ee3487a9301e0efae94c449
- Service: https://services8.arcgis.com/vVsGmpWOxUEQGPFl/arcgis/rest/services/Steelhead_Abundance_0124/FeatureServer
- Layer: `Steelhead_Abundance_0124` (`esriGeometryPolyline`)
- Owner: `MendoPBS.GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
