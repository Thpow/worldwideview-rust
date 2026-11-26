# Incorporated Places: Incorporated_Places

WorldWideView Rust data-source package for `arcgis.1eb2d2ce3349.l0`.

ArcGIS FeatureServer layer 'Incorporated_Places' from 'Incorporated Places'. This feature layer, utilizing National Geospatial Data Asset (NGDA) data from the U.S. Census Bureau, displays Incorporated Places (legal entities). 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1eb2d2ce33494e23a414336abd0b0ff8
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/TIGERweb_Incorporated_Places_v1/FeatureServer
- Layer: `Incorporated_Places` (`esriGeometryPolygon`)
- Owner: `layermanager`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
