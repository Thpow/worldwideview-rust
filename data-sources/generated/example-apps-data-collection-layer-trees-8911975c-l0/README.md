# Example Apps Data Collection layer — Trees

WorldWideView Rust data-source package for `arcgis.8911975ccd38.l0`.

ArcGIS FeatureServer layer 'Trees' from 'Example Apps Data Collection layer'. Feature Layer of Portland street trees, their attributes, as well as related inspection information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8911975ccd384697b296ee26b572cc28
- Service: https://services2.arcgis.com/ZQgQTuoyBrtmoGdP/arcgis/rest/services/Mobile_Data_Collection_WFL1/FeatureServer
- Layer: `Trees` (`esriGeometryPoint`)
- Owner: `ArcGISRuntimeSDK`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
