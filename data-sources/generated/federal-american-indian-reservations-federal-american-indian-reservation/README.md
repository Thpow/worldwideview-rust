# Federal American Indian Reservations: Federal_American_Indian_Reservations

WorldWideView Rust data-source package for `arcgis.41a17452810f.l0`.

ArcGIS FeatureServer layer 'Federal_American_Indian_Reservations' from 'Federal American Indian Reservations'. This feature layer, utilizing National Geospatial Data Asset (NGDA) data from the U.S. Census Bureau, displays federally recognized American Indian reservations. This layer is checked weekly for updates.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=41a17452810f4b6f819924f8638c520f
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/Federal_American_Indian_Reservations_v1/FeatureServer
- Layer: `Federal_American_Indian_Reservations` (`esriGeometryPolygon`)
- Owner: `Esri_US_Federal_Data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
