# CO Counties Drought Status — co counties drought status inventory

WorldWideView Rust data-source package for `arcgis.ec14961cfa17.l0`.

ArcGIS FeatureServer layer 'co_counties_drought_status_inventory' from 'CO Counties Drought Status'. County shapefile with current drought plan activation and drought plan inventory data

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ec14961cfa174d4690289492d5fc5999
- Service: https://services9.arcgis.com/TJruJkDTg7aeRw3Z/arcgis/rest/services/CO_Counties_Drought_Status/FeatureServer
- Layer: `co_counties_drought_status_inventory` (`esriGeometryPolygon`)
- Owner: `rspies`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
