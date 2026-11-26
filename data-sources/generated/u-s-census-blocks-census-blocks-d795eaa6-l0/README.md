# U.S. Census Blocks (Esri US Federal Data)

WorldWideView Rust data-source package for `arcgis.d795eaa6ee7a.l0`.

ArcGIS FeatureServer layer 'Census_Blocks' from 'U.S. Census Blocks'. This feature layer, utilizing National Geospatial Data Asset (NGDA) data from the U.S. Census Bureau, displays Census Blocks in the United States. Blocks are statistical areas bounded by visible features, non-visible boundaries, and short line-of-sight extensions. This layer is checked weekly for updates

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d795eaa6ee7a40bdb2efeb2d001bf823
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/US_Census_Blocks_v1/FeatureServer
- Layer: `Census_Blocks` (`esriGeometryPolygon`)
- Owner: `Esri_US_Federal_Data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
