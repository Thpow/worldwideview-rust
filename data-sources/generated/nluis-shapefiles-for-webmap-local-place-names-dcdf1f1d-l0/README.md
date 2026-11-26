# NLUIS shapefiles for Webmap — Local Place Names

WorldWideView Rust data-source package for `arcgis.dcdf1f1de7aa.l0`.

ArcGIS FeatureServer layer 'Local_Place_Names' from 'NLUIS_shapefiles_for_Webmap'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dcdf1f1de7aa4a60bb97d8f0cb42066b
- Service: https://services7.arcgis.com/oRWmoPPtXpdPlArx/arcgis/rest/services/NLUIS_shapefiles_for_Webmap/FeatureServer
- Layer: `Local_Place_Names` (`esriGeometryPoint`)
- Owner: `tsagriff_kivia`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
