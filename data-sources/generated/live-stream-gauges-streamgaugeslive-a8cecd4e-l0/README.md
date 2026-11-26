# Live Stream Gauges — Stream Gauges Live (Carmel Wastewater)

WorldWideView Rust data-source package for `arcgis.a8cecd4e9080.l0`.

ArcGIS FeatureServer layer 'StreamGaugesLive' from 'Live Stream Gauges'. Information on the amount of water flowing in streams and rivers is critical to the management of water resources, emergency response to flooding, fisheries management, and many other uses. This layer provides access to near real-time stream gauge readings compiled from a variety of agencies and organizations. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a8cecd4e90804da194aa4523f663a11c
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/Live_Stream_Gauges_v1/FeatureServer
- Layer: `StreamGaugesLive` (`esriGeometryPoint`)
- Owner: `CarmelWastewater`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
