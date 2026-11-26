# OpenData — Polling Places

WorldWideView Rust data-source package for `arcgis.6617187b27a6.l29`.

ArcGIS FeatureServer layer 'Polling Places' from 'OpenData'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6617187b27a643ecba222a96c9375831
- Service: https://services-eu1.arcgis.com/GW28l5eWXBvF6Gw5/arcgis/rest/services/OpenData/FeatureServer
- Layer: `Polling Places` (`esriGeometryPoint`)
- Owner: `reillyl@southayrshire`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
