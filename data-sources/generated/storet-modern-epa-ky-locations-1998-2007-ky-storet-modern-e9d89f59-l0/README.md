# Ky Storet Modern

WorldWideView Rust data-source package for `arcgis.e9d89f595cd1.l0`.

ArcGIS FeatureServer layer 'Ky_STORET_Modern' from 'STORET Modern (EPA) - KY Locations (1998-2007)'. The Legacy Data Center (LDC) contains historical water quality data dating back to the early part of the 20th century and collected up to the end of 1998. STORET contains data collected beginning in 1999, along with older data that has been properly documented and migrated from the LDC. Both systems contain raw biological, chemical, and physical da

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e9d89f595cd14769b764579dbf8df94f
- Service: https://services3.arcgis.com/ghsX9CKghMvyYjBU/arcgis/rest/services/Ky_EPPC_STORET_Modern_EPA_1998to2007/FeatureServer
- Layer: `Ky_STORET_Modern` (`esriGeometryPoint`)
- Owner: `Kentucky_DGI`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
