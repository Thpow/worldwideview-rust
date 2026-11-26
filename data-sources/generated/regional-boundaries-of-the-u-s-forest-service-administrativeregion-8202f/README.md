# Regional Boundaries of the U.S. Forest Service — Administrative Region

WorldWideView Rust data-source package for `arcgis.8202f97b002a.l0`.

ArcGIS FeatureServer layer 'AdministrativeRegion' from 'Regional Boundaries of the U.S. Forest Service'. This feature layer, utilizing data from the U.S. Forest Service, depicts the agency's regional boundaries. This layer is checked weekly for updates.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8202f97b002a4973ad08b7a9f3bb1ee6
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/S_USA_AdministrativeRegion_gdb_1/FeatureServer
- Layer: `AdministrativeRegion` (`esriGeometryPolygon`)
- Owner: `Federal_User_Community`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
