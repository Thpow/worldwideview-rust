# USACE River Mile Markers

WorldWideView Rust data-source package for `arcgis.dfd66d8636f0.l0`.

ArcGIS FeatureServer layer 'River Mile Markers' from 'USACE River Mile Markers'. Sequential mile positions of navigable inland waterways and the Gulf Intracoastal Waterway.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dfd66d8636f048ba8e1b58971d794183
- Service: https://services7.arcgis.com/n1YM8pTrFmm7L4hs/arcgis/rest/services/usace_river_mile_markers/FeatureServer
- Layer: `River Mile Markers` (`esriGeometryPoint`)
- Owner: `tnm_help_USGS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
