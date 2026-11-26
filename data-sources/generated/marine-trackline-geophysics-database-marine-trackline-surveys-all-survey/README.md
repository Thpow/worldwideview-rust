# Marine Trackline Geophysics Database — Marine Trackline Surveys All Survey Types

WorldWideView Rust data-source package for `arcgis.51591003945a.l0`.

ArcGIS FeatureServer layer 'Marine_Trackline_Surveys_All_Survey_Types' from 'Marine Trackline Geophysics Database'. This feature layer, utilizing National Geospatial Data Asset (NGDA) data from the National Oceanic and Atmospheric Administration, displays global bathymetry, magnetic, gravity and seismic shot point navigation data. This layer is checked weekly for updates.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=51591003945a418f94815fe944c0b5c8
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/Trackline_Combined_Dynamic_v1/FeatureServer
- Layer: `Marine_Trackline_Surveys_All_Survey_Types` (`esriGeometryPolyline`)
- Owner: `Esri_US_Federal_Data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
