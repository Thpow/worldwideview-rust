# Texas Submerged Land Tracts — Tract Numbers

WorldWideView Rust data-source package for `arcgis.1da92b0d158a.l4`.

ArcGIS FeatureServer layer 'Tract Numbers' from 'Texas Submerged Land Tracts'. Original Texas Land Survey of Submerged Lands . State-owned tracts in bays and gulf waters - three marine leagues (about 10.3 miles) into the Gulf of Mexico.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1da92b0d158a48cf81333ce60f0228d3
- Service: https://services1.arcgis.com/YWG34dhJxrbxQWdF/arcgis/rest/services/Texas_Submerged_Land_Tracts/FeatureServer
- Layer: `Tract Numbers` (`esriGeometryPoint`)
- Owner: `TxGLOGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
