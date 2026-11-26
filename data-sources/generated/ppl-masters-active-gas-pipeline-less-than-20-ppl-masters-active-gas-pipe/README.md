# PPL Masters Active Gas Pipeline Less than 20

WorldWideView Rust data-source package for `arcgis.6771e6a51e99.l0`.

ArcGIS FeatureServer layer 'PPL_MASTERS_Active_Gas_Pipeline_Less_Than_20' from 'PPL Masters Active Gas Pipeline Less than 20'. PPL MASTERS Active Gas Pipeline Less Than 20" Queried using Select*From TIMSTABS.PPL_MASTERS WHERE: STATUS_CODE = 'ACT' AND PROD_CODE in ( 'GASH', 'BLGH', 'G/O', 'GAS', 'FLG', 'G/C', 'LIFT', 'SPLY', 'NGER') and PPL_SIZE_CODE < '20'

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6771e6a51e994f32a6f703e8a2fc402d
- Service: https://services5.arcgis.com/g7OtfotLzNoMMSUp/arcgis/rest/services/PPL_Masters_Active_Gas_Pipeline_Less_than_20/FeatureServer
- Layer: `PPL_MASTERS_Active_Gas_Pipeline_Less_Than_20` (`esriGeometryPolyline`)
- Owner: `coatsl@mms.gov_BOBSON`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
