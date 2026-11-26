# EV379 Final Project — Mission Points

WorldWideView Rust data-source package for `arcgis.c35c1c4aa7f2.l1`.

ArcGIS FeatureServer layer 'Mission Points' from 'EV379 Final Project_WFL1'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c35c1c4aa7f241c392c54b2994421d9f
- Service: https://services2.arcgis.com/TSIJRCUq2X813XVI/arcgis/rest/services/EV379_Final_Project_WFL1/FeatureServer
- Layer: `Mission Points` (`esriGeometryPoint`)
- Owner: `carter.kelly@westpoint.edu_usma`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
