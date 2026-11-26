# GNP Interactive Map — canadacampsite

WorldWideView Rust data-source package for `arcgis.3bc140943e38.l0`.

ArcGIS FeatureServer layer 'canadacampsite' from 'GNP_InteractiveMap_WFL1'. This is an interactive map of Glacier National Park in Montana for GEOG 180 Assignment 5.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3bc140943e3841fda3bf14fa69ec08d8
- Service: https://services7.arcgis.com/2hYXmwteFLemN5bW/arcgis/rest/services/GNP_InteractiveMap_WFL1/FeatureServer
- Layer: `canadacampsite` (`esriGeometryPoint`)
- Owner: `cbeale@ucla.edu_gisucla`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
