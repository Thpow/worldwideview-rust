# Current Wildfire Perimeters — Current Incidents

WorldWideView Rust data-source package for `arcgis.9413b50fd7c3.l0`.

ArcGIS FeatureServer layer 'Current_Incidents' from 'Current Wildfire Perimeters'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9413b50fd7c34fd896921d8e52cdaecf
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/USA_Wildfires_v1/FeatureServer
- Layer: `Current_Incidents` (`esriGeometryPoint`)
- Owner: `RideBDR`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
