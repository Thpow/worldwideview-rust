# Live Stream Gauges — Stream Gauges Live (esri livefeeds2)

WorldWideView Rust data-source package for `arcgis.81c5a9f2a270.l0`.

ArcGIS FeatureServer layer 'StreamGaugesLive' from 'Live Stream Gauges'. Stream gauge observations of stage height and discharge contributed by the global GIS community.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=81c5a9f2a2704d54a49042a44eefa5d3
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/Live_Stream_Gauges_v1/FeatureServer
- Layer: `StreamGaugesLive` (`esriGeometryPoint`)
- Owner: `esri_livefeeds2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
