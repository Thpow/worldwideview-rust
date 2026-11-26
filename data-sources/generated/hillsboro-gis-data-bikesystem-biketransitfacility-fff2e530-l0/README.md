# Hillsboro GIS Data — BikeSystem Bike Transit Facility

WorldWideView Rust data-source package for `arcgis.fff2e530da60.l0`.

ArcGIS FeatureServer layer 'BikeSystem_BikeTransitFacility' from 'Hillsboro GIS Data'. A collection of data from Hillsboro and RLIS. More data will be added as we get it from Hillsboro.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fff2e530da6044fba468c37df3417c58
- Service: https://services2.arcgis.com/6Miy5NqQWjMYTGFY/arcgis/rest/services/Hillsboro_GIS_Data/FeatureServer
- Layer: `BikeSystem_BikeTransitFacility` (`esriGeometryPoint`)
- Owner: `sseaman_pdxedu`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
