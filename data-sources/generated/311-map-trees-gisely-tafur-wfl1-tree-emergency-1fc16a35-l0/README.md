# 311 Map Trees Gisely Tafur — Tree Emergency

WorldWideView Rust data-source package for `arcgis.1fc16a35bfac.l0`.

ArcGIS FeatureServer layer 'Tree Emergency' from '311 Map Trees _ Gisely Tafur_WFL1'. Interactive map of Pittsburgh 311 tree removal requests, showing routine, high priority, and emergency calls, with neighborhood labels and request attributes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1fc16a35bfac401cb7111d22c88383d2
- Service: https://services2.arcgis.com/zzN1kKcv4jyJtkCg/arcgis/rest/services/311_Map_Trees___Gisely_Tafur_WFL1/FeatureServer
- Layer: `Tree Emergency` (`esriGeometryPoint`)
- Owner: `gtafurta_ucirvine`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
