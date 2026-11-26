# Census ZIP Code Tabulation Areas: Census_ZIP_Code_Tabulation_Areas

WorldWideView Rust data-source package for `arcgis.c455b5fdb90f.l0`.

ArcGIS FeatureServer layer 'Census_ZIP_Code_Tabulation_Areas' from 'Census ZIP Code Tabulation Areas'. This feature layer, utilizing National Geospatial Data Asset (NGDA) data from the U.S. Census Bureau, displays ZIP Code Tabulation Areas in the United States. These areas are approximate areal representations of U.S. Postal Service ZIP Code service areas. This layer is checked weekly for updates.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c455b5fdb90f4734b9dda689f5cdf802
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/Census_ZIP_Code_Tabulation_Areas_2010_v1/FeatureServer
- Layer: `Census_ZIP_Code_Tabulation_Areas` (`esriGeometryPolygon`)
- Owner: `Esri_US_Federal_Data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
