# PPL Masters Active Gas Pipeline 20 and Greater

WorldWideView Rust data-source package for `arcgis.c3c35b28e7f8.l0`.

ArcGIS FeatureServer layer 'PPL_Masters_Active_Gas_Pipeline_20_and_Greater' from 'PPL Masters Active Gas Pipeline 20 and Greater'. PPL Masters Active Gas Pipeline 20" and Greater Queried using Select*From TIMSTABS.PPL_MASTERS WHERE: STATUS_CODE = 'ACT' AND PROD_CODE in ( 'GASH', 'BLGH', 'G/O', 'GAS', 'FLG', 'G/C', 'LIFT', 'SPLY', 'NGER') and PPL_SIZE_CODE >= '20' AND NOT "SDE_COMPANY_DESG" = 'GULFSTREAM NATURAL GAS SYSTEM '

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c3c35b28e7f8433db6d732c9d3b7b715
- Service: https://services5.arcgis.com/g7OtfotLzNoMMSUp/arcgis/rest/services/PPL_Masters_Active_Gas_Pipeline_20_and_Greater/FeatureServer
- Layer: `PPL_Masters_Active_Gas_Pipeline_20_and_Greater` (`esriGeometryPolyline`)
- Owner: `coatsl@mms.gov_BOBSON`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
