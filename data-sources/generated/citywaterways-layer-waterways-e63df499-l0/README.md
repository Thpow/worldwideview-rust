# City Waterways Layer — Waterways

WorldWideView Rust data-source package for `arcgis.e63df4994e91.l0`.

ArcGIS FeatureServer layer 'WATERWAYS' from 'CityWaterways_Layer'. City Waterways, based on CCGIS data layer downloaded July 2018 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e63df4994e9149b580a4e8a489ca5856
- Service: https://services2.arcgis.com/5JLRlSJ1GZgyherX/arcgis/rest/services/CityWaterways_Layer/FeatureServer
- Layer: `WATERWAYS` (`esriGeometryPolygon`)
- Owner: `ToddHelt`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
