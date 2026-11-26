# Data Stream Customer Application AGOL View — Cell Towers

WorldWideView Rust data-source package for `arcgis.e42627c66928.l0`.

ArcGIS FeatureServer layer 'Cell_Towers' from 'Data_Stream_Customer_Application_AGOL_View'. This mapping application is to assist users in determining their proximity to a Data Stream tower and which service area they fall within.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e42627c6692840b6ad102f20a8f72567
- Service: https://services.arcgis.com/oAoeYJ1kqmAwcEC2/arcgis/rest/services/Data_Stream_Customer_Application_AGOL_View/FeatureServer
- Layer: `Cell_Towers` (`esriGeometryPoint`)
- Owner: `dan.stell`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
