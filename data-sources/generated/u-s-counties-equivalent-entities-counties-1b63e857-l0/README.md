# U.S. Counties & Equivalent Entities — Counties

WorldWideView Rust data-source package for `arcgis.1b63e857b959.l0`.

ArcGIS FeatureServer layer 'Counties' from 'U.S. Counties & Equivalent Entities'. This feature layer, utilizing National Geospatial Data Asset (NGDA) data from the U.S. Census Bureau, depicts counties and their equivalent entities in the United States. This layer is checked weekly for updates

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1b63e857b9594fcaa6f64445f6844526
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/TIGERweb_Counties_v1/FeatureServer
- Layer: `Counties` (`esriGeometryPolygon`)
- Owner: `Esri_US_Federal_Data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
