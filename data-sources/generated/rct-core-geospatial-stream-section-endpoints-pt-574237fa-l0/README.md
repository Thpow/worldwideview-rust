# RCT Core Geospatial — Stream Section Endpoints pt

WorldWideView Rust data-source package for `arcgis.574237facc70.l0`.

ArcGIS FeatureServer layer 'Stream_Section_Endpoints_pt' from 'RCT Core Geospatial'. The River Conditions Tool supports drought management planning as a one-stop shop that summarizes watershed information including real-time Montana Fish Wildlife and Parks data, Montana DNRC, Colorado DWR, and USGS gage readings, and predetermined watershed conservation targets.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=574237facc704591b5a85c54d07e05b0
- Service: https://services.arcgis.com/QVENGdaPbd4LUkLV/arcgis/rest/services/RCT_Support/FeatureServer
- Layer: `Stream_Section_Endpoints_pt` (`esriGeometryPoint`)
- Owner: `matthew_heller@fws.gov_fws`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
