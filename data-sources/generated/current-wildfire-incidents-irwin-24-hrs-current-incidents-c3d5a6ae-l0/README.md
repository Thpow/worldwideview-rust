# Current Wildfire Incidents (IRWIN) 24 hrs — Current Incidents

WorldWideView Rust data-source package for `arcgis.c3d5a6ae1c16.l0`.

ArcGIS FeatureServer layer 'Current_Incidents' from 'Current Wildfire Incidents (IRWIN) 24 hrs'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c3d5a6ae1c1645faba2d572206c4244e
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/USA_Wildfires_v1/FeatureServer
- Layer: `Current_Incidents` (`esriGeometryPoint`)
- Owner: `hstatter@frontlinewildfire.com`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
