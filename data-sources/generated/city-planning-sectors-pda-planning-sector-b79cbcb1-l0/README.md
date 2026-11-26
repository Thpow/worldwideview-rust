# City Planning Sectors — PDA Planning Sector

WorldWideView Rust data-source package for `arcgis.b79cbcb19ecb.l0`.

ArcGIS FeatureServer layer 'PDA_PLANNING_SECTOR' from 'City_Planning_Sectors'. City Planning Sectors are primarily used to organize planning information, such as population, housing, and land absorption, into logical areas of the city for analysis and description of growth and change.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b79cbcb19ecb4b3ea09d2ddd13ad2c75
- Service: https://services1.arcgis.com/AVP60cs0Q9PEA8rH/arcgis/rest/services/City_Planning_Sectors/FeatureServer
- Layer: `PDA_PLANNING_SECTOR` (`esriGeometryPolygon`)
- Owner: `calgary.ca`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
