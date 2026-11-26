# National Inventory of Dams: Dams

WorldWideView Rust data-source package for `arcgis.a4c195b7a6b7.l0`.

ArcGIS FeatureServer layer 'Dams' from 'National Inventory of Dams'. This feature layer, utilizing National Geospatial Data Asset (NGDA) data from the U.S. Army Corps of Engineers, displays dams within the United States, Puerto Rico and Guam. This layer is checked weekly for updates.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a4c195b7a6b74f278ff43e5d60c6915d
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/NID_v1/FeatureServer
- Layer: `Dams` (`esriGeometryPoint`)
- Owner: `Esri_US_Federal_Data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
