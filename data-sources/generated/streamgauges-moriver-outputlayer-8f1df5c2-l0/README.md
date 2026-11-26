# Stream Gauges MORiver — outputLayer

WorldWideView Rust data-source package for `arcgis.8f1df5c2d2c5.l0`.

ArcGIS FeatureServer layer 'outputLayer' from 'StreamGauges_MORiver'. Feature class joing Missouri River mile markers with the USGS/ESRI LiveFeeds stream gauge data, allowing us to sort by river mile in the MO Rivers and Streams Monitoring Experience Builder.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8f1df5c2d2c549ada0dff8996044f064
- Service: https://services2.arcgis.com/jWXb6JPWtBjOCalT/arcgis/rest/services/StreamGauges_MORiver/FeatureServer
- Layer: `outputLayer` (`esriGeometryPoint`)
- Owner: `wolfeb_MOSEMA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
