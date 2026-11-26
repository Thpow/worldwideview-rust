# FinalMap Hydrologic Dashboard — USGS Discharge Locations

WorldWideView Rust data-source package for `arcgis.cc710ccd32b6.l0`.

ArcGIS FeatureServer layer 'USGS_Discharge_Locations' from 'FinalMap_Hydrologic_Dashboard'. Feature class data designed to support the development of the Final Hydrologic Map used for the Great Plains Texas EFIT Hydrologic Dashboard.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cc710ccd32b64b9eaeeb05967a4b70bd
- Service: https://services1.arcgis.com/1mtXwieMId59thmg/arcgis/rest/services/FinalMap_Hydrologic_Dashboard/FeatureServer
- Layer: `USGS_Discharge_Locations` (`esriGeometryPoint`)
- Owner: `TPWD_CoastalFisheries`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
