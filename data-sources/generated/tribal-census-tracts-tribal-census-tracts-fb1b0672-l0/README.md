# Tribal Census Tracts: Tribal_Census_Tracts

WorldWideView Rust data-source package for `arcgis.fb1b06723231.l0`.

ArcGIS FeatureServer layer 'Tribal_Census_Tracts' from 'Tribal Census Tracts'. This feature layer, utilizing National Geospatial Data Asset (NGDA) data from the U.S. Census Bureau, depicts American Indian tribal census tracts. This layer is checked weekly for updates.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fb1b067232314b719ae74fb5c4b94199
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/Tribal_Census_Tracts_v1/FeatureServer
- Layer: `Tribal_Census_Tracts` (`esriGeometryPolygon`)
- Owner: `Esri_US_Federal_Data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
