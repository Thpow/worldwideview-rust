# Monthly Global Max Temperature 1981-2010

WorldWideView Rust data-source package for `arcgis.bd2f741bca1f.l4`.

ArcGIS FeatureServer layer 'Monthly Global Max Temperature 1981-2010' from 'Monthly Global Max Temperature 1981-2010'. Monthly averages of maximum surface temperature (°C) for 1981-2010 from CRU TS (v. 4.06) dataset. It is provided on the WGS84 grid which measures approximately 60km x 60km at the equator. This dataset forms part of the Met Office Climate Data Portal service where other datasets can be found: https://climatedataportal.metoffice.gov.uk/

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bd2f741bca1f4df5b0a37fac0b920706
- Service: https://services.arcgis.com/Lq3V5RFuTBC9I7kv/arcgis/rest/services/Monthly_Global_Max_Temperature_1981_2010/FeatureServer
- Layer: `Monthly Global Max Temperature 1981-2010` (`esriGeometryPolygon`)
- Owner: `MetOffice_data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
