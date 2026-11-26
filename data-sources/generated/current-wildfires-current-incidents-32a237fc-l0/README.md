# Current Wildfires — Current Incidents

WorldWideView Rust data-source package for `arcgis.32a237fc4954.l0`.

ArcGIS FeatureServer layer 'Current_Incidents' from 'Current Wildfires'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=32a237fc49544dc780e9e02cf6784cca
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/USA_Wildfires_v1/FeatureServer
- Layer: `Current_Incidents` (`esriGeometryPoint`)
- Owner: `mendicott@esri.com_prof_services`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
