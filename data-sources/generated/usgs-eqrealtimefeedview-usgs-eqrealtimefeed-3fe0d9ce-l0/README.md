# USGS EQ Real Time Feed View — usgs eqrealtimefeed

WorldWideView Rust data-source package for `arcgis.3fe0d9ce7383.l0`.

ArcGIS FeatureServer layer 'usgs_eqrealtimefeed' from 'USGS_EQRealTimeFeedView'. View layer for aggregated Earthquake data, pulled from USGS Real time feed

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3fe0d9ce738340d5b4520653d5ee5e09
- Service: https://services1.arcgis.com/utFj6xjAHT9GdIit/arcgis/rest/services/USGS_EQRealTimeFeedView/FeatureServer
- Layer: `usgs_eqrealtimefeed` (`esriGeometryPoint`)
- Owner: `CUSEC_RCOP`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
