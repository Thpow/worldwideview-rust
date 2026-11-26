# Consolidated Cities: Consolidated_Cities

WorldWideView Rust data-source package for `arcgis.c15709334a5c.l0`.

ArcGIS FeatureServer layer 'Consolidated_Cities' from 'Consolidated Cities'. This feature layer, utilizing National Geospatial Data Asset (NGDA) data from the U. S. Census Bureau, displays consolidated cities within the United States. This layer is checked weekly for updates

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c15709334a5c4ac6bab1f9859993b817
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/Consolidated_Cities_v1/FeatureServer
- Layer: `Consolidated_Cities` (`esriGeometryPolygon`)
- Owner: `Esri_US_Federal_Data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
