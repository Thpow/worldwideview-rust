# USACE Military Districts

WorldWideView Rust data-source package for `arcgis.c12cd7878abf.l0`.

ArcGIS FeatureServer layer 'USACE Military Districts' from 'USACE Military Districts'. Polygons showing USACE Military District boundaries.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c12cd7878abf4b5cae6442cf4007e0d2
- Service: https://services7.arcgis.com/n1YM8pTrFmm7L4hs/arcgis/rest/services/usace_mil_dist/FeatureServer
- Layer: `USACE Military Districts` (`esriGeometryPolygon`)
- Owner: `usace_crrel_als`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
