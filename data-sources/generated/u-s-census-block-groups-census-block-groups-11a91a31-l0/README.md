# U.S. Census Block Groups: Census Block Groups

WorldWideView Rust data-source package for `arcgis.11a91a31e9fd.l0`.

ArcGIS FeatureServer layer 'Census Block Groups' from 'U.S. Census Block Groups'. This feature layer, utilizing National Geospatial Data Asset (NGDA) data from the U.S. Census Bureau, displays Census Block Groups in the 50 states, the District of Columbia, and Puerto Rico. This layer is checked weekly for updates.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=11a91a31e9fd40b3b2a56d88a7773304
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/USA_Block_Groups_v1/FeatureServer
- Layer: `Census Block Groups` (`esriGeometryPolygon`)
- Owner: `Esri_US_Federal_Data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
