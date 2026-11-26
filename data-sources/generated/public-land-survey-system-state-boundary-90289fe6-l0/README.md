# Public Land Survey System — State Boundary

WorldWideView Rust data-source package for `arcgis.90289fe691db.l0`.

ArcGIS FeatureServer layer 'State_Boundary' from 'Public Land Survey System'. This feature layer, utilizing National Geospatial Data Asset (NGDA) data from the Bureau of Land Management data, displays the Public Land Survey System (PLSS) in the United States. This layer is checked annually for updates

- ArcGIS item: https://www.arcgis.com/home/item.html?id=90289fe691db470195f6511454ede315
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/Public_Land_Survey_System_view/FeatureServer
- Layer: `State_Boundary` (`esriGeometryPolygon`)
- Owner: `Esri_US_Federal_Data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
