# Waterway Networks — Waterway Network Node

WorldWideView Rust data-source package for `arcgis.ace7645d3056.l0`.

ArcGIS FeatureServer layer 'Waterway_Network_Node' from 'Waterway Networks'. The National Waterway Network (NWN) is a geographic database of navigable waterways and channels in and around the United States, for analytical studies of navigation performance, for compiling commodity flow statistics, and for mapping purposes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ace7645d305647448a84492a3b909d48
- Service: https://services7.arcgis.com/n1YM8pTrFmm7L4hs/arcgis/rest/services/Waterway_Networks/FeatureServer
- Layer: `Waterway_Network_Node` (`esriGeometryPoint`)
- Owner: `usace_iwr_cac`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
