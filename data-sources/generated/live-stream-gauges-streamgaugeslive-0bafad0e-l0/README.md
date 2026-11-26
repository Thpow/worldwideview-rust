# Live Stream Gauges — Stream Gauges Live (lc.ago.user)

WorldWideView Rust data-source package for `arcgis.0bafad0e012d.l0`.

ArcGIS FeatureServer layer 'StreamGaugesLive' from 'Live Stream Gauges '. Live Stream Data published and updated by ESRI. Contains multiple sources including USGS, NOAA, etc.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0bafad0e012d4d65845df6c16f1c0665
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/Live_Stream_Gauges_v1/FeatureServer
- Layer: `StreamGaugesLive` (`esriGeometryPoint`)
- Owner: `lc.ago.user`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
