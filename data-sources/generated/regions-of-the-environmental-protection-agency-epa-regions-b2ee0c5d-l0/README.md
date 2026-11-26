# Regions of the Environmental Protection Agency — EPA Regions

WorldWideView Rust data-source package for `arcgis.b2ee0c5d62db.l0`.

ArcGIS FeatureServer layer 'EPA_Regions' from 'Regions of the Environmental Protection Agency'. This feature layer, utilizing data from the U.S. Environmental Protection Agency, displays EPA regions in the United States. This layer is checked annually for updates. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b2ee0c5d62db4d1e98e2e7bd0e2c37e5
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/EPA_Regions/FeatureServer
- Layer: `EPA_Regions` (`esriGeometryPolygon`)
- Owner: `Federal_User_Community`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
