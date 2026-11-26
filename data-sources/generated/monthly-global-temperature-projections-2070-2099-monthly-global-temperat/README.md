# Monthly Global Temperature Projections 2070-2099

WorldWideView Rust data-source package for `arcgis.83b63591e654.l4`.

ArcGIS FeatureServer layer 'Monthly Global Temperature Projections 2070-2099' from 'Monthly Global Temperature Projections 2070-2099'. This data shows the monthly averages of surface temperature (°C) for 2070-2099 using a combination of the CRU TS (v. 4.06) and UKCP18 global RCP2.6 (aggressive mitigation scenario where greenhouse gas emissions are strongly reduced) datasets. It is provided on the WGS84 grid which measures approximately 60km x 60km (latitude x longitude) at the equ

- ArcGIS item: https://www.arcgis.com/home/item.html?id=83b63591e654472c9756d72d197454de
- Service: https://services.arcgis.com/Lq3V5RFuTBC9I7kv/arcgis/rest/services/Monthly_Global_Temperature_Projections_2070_2099/FeatureServer
- Layer: `Monthly Global Temperature Projections 2070-2099` (`esriGeometryPolygon`)
- Owner: `MetOffice_data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
