# APPA Mile Points From Springer Mountain — MilePoints

WorldWideView Rust data-source package for `arcgis.5308c5e56966.l0`.

ArcGIS FeatureServer layer 'MilePoints' from 'APPA Mile Points From Springer Mountain'. Referecne Points at .5 mile interval. Not intended to be use for navigation. Distances come from GIS data not guide books or other navigation APPs.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5308c5e569664837a8790b99ef516119
- Service: https://services1.arcgis.com/fBc8EJBxQRMcHlei/arcgis/rest/services/MilePointsFromSpringer/FeatureServer
- Layer: `MilePoints` (`esriGeometryPoint`)
- Owner: `jlfoster@nps.gov_nps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
