# CDI Map2 — Areas of Interest

WorldWideView Rust data-source package for `arcgis.a2b940ce2d89.l65`.

ArcGIS FeatureServer layer 'Areas of Interest' from 'CDI Map2_WFL1'. Map showing infrastructure (buildings and roads) at risk to multiple flooding hazards. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a2b940ce2d894c9cbe954dcd10010e95
- Service: https://services1.arcgis.com/s7sf6tjwacbC63i1/arcgis/rest/services/CDI_Map2_WFL1/FeatureServer
- Layer: `Areas of Interest` (`esriGeometryPoint`)
- Owner: `joseph.dwyer_uvigeocas11`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
