# Live Stream Gauges — Stream Gauges Live (FEMA HUB)

WorldWideView Rust data-source package for `arcgis.04ec5f03fe78.l0`.

ArcGIS FeatureServer layer 'StreamGaugesLive' from 'Live_Stream_Gauges_v1'. Live Stream Gauge data. Owned by NOAA or USGS. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=04ec5f03fe7843d7a0b7eb1bb61b9dfd
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/Live_Stream_Gauges_v1/FeatureServer
- Layer: `StreamGaugesLive` (`esriGeometryPoint`)
- Owner: `FEMA_HUB`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
