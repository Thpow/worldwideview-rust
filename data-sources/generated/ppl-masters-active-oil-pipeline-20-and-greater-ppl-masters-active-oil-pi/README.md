# PPL Masters Active Oil Pipeline 20 and Greater

WorldWideView Rust data-source package for `arcgis.b338dc6387a6.l0`.

ArcGIS FeatureServer layer 'PPL_MASTERS_Active_Oil_Pipeline_20_and_Greater' from 'PPL Masters Active Oil Pipeline 20 and Greater'. PPL MASTERS Active Oil Pipeline 20" and Greater Queried using Select*From TIMSTABS.PPL_MASTERS WHERE: STATUS_CODE = 'ACT' AND PROD_CODE in ( 'BLKO', 'COND', 'G/O', 'OIL', 'O/W', 'BLOH', 'OILH') AND PPL_SIZE_CODE >= '20'

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b338dc6387a643f4b19aa25d97957b81
- Service: https://services5.arcgis.com/g7OtfotLzNoMMSUp/arcgis/rest/services/PPL_Masters_Active_Oil_Pipeline_20_and_Greater/FeatureServer
- Layer: `PPL_MASTERS_Active_Oil_Pipeline_20_and_Greater` (`esriGeometryPolyline`)
- Owner: `coatsl@mms.gov_BOBSON`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
