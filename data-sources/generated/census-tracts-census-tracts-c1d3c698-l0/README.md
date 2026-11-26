# Census Tracts (Esri US Federal Data)

WorldWideView Rust data-source package for `arcgis.c1d3c698d1f6.l0`.

ArcGIS FeatureServer layer 'Census_Tracts' from 'Census Tracts'. This feature layer, utilizing National Geospatial Data Asset (NGDA) data from the U.S. Census Bureau, depicts Census Tracts in the United States. This layer is checked weekly for updates.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c1d3c698d1f6413b9d74877aa195468c
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/US_Census_Tracts_v1/FeatureServer
- Layer: `Census_Tracts` (`esriGeometryPolygon`)
- Owner: `Esri_US_Federal_Data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
