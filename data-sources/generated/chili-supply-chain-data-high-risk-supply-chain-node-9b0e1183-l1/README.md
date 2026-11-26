# Chili Supply Chain Data — High Risk Supply Chain Node

WorldWideView Rust data-source package for `arcgis.9b0e118359ae.l1`.

ArcGIS FeatureServer layer 'High Risk Supply Chain Node' from 'Chili_Supply_Chain_Data'. Data associated with the chili supply chain demo.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9b0e118359ae4f42b627368ec87803b0
- Service: https://services7.arcgis.com/85E8yrjEGbCKVQjw/arcgis/rest/services/Chili_Supply_Chain_Data/FeatureServer
- Layer: `High Risk Supply Chain Node` (`esriGeometryPoint`)
- Owner: `proberie_deloittedemo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
