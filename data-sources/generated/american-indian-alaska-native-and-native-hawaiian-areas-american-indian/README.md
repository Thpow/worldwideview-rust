# American Indian, Alaska Native, and Native Hawaiian Areas: American_Indian_Alaska_Native_and_Native_Hawaiian_Areas

WorldWideView Rust data-source package for `arcgis.70c973c7e489.l0`.

ArcGIS FeatureServer layer 'American_Indian_Alaska_Native_and_Native_Hawaiian_Areas' from 'American Indian, Alaska Native, and Native Hawaiian Areas'. This feature layer, utilizing National Geospatial Data Asset (NGDA) data from the U.S. Census Bureau, displays reservations, lands, statistical areas, and joint-use areas recognized as Federal, State, and Tribal entities. This layer is checked weekly for updates.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=70c973c7e48949f9845e320f3b79a1d7
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/AIANNHA_v1/FeatureServer
- Layer: `American_Indian_Alaska_Native_and_Native_Hawaiian_Areas` (`esriGeometryPolygon`)
- Owner: `Esri_US_Federal_Data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
