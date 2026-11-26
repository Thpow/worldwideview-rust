# River Mile Markers

WorldWideView Rust data-source package for `arcgis.604cdc08fe7d.l0`.

ArcGIS FeatureServer layer 'River Mile Markers' from 'River Mile Markers'. The Navigation Mile Marker dataset is a collection of over 11,000 waterway milepoints that describe the physical locations of individual mile-markers along inland navigation waterways in the United States. The file includes data primarily sourced from the Corps of Engineers Inland Electronic Navigation Charts (IENC) and additionally contains milepo

- ArcGIS item: https://www.arcgis.com/home/item.html?id=604cdc08fe7d43cb90a0584a0b198875
- Service: https://services7.arcgis.com/n1YM8pTrFmm7L4hs/arcgis/rest/services/usace_river_mile_markers/FeatureServer
- Layer: `River Mile Markers` (`esriGeometryPoint`)
- Owner: `usace_iwr_cac`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
