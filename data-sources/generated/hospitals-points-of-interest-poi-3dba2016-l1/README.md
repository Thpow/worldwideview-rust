# Hospitals — Points Of Interest (POI)

WorldWideView Rust data-source package for `arcgis.3dba2016f1be.l1`.

ArcGIS FeatureServer layer 'Points Of Interest (POI)' from 'Hospitals'. Hospital features for the University of California San Diego (UCSD)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3dba2016f1be43c98935164e6505b83e
- Service: https://services9.arcgis.com/mXNwDpiENQiMIzRv/arcgis/rest/services/Hospitals/FeatureServer
- Layer: `Points Of Interest (POI)` (`esriGeometryPoint`)
- Owner: `AdminAGO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
