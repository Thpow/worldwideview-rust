# AMC NPMP — Actively conserved historic place

WorldWideView Rust data-source package for `arcgis.ca1682068c13.l0`.

ArcGIS FeatureServer layer 'Actively conserved historic place' from 'Draft AMC NPMP Web Map'. Map layers for draft AMC NPMP web map. Labels and pop-ups pre-configured. Add PCL, park boundary, tracks and marine reserves once in AGOL. Use other aircraft access zone layer. Did not work here.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ca1682068c1348a9903b7880e05beb90
- Service: https://services1.arcgis.com/3JjYDyG3oajxU6HO/arcgis/rest/services/Draft_AMC_NPMP_Web_Map/FeatureServer
- Layer: `Actively conserved historic place` (`esriGeometryPoint`)
- Owner: `DOC_admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
