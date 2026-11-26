# Live Stream Gauges — Stream Gauges Live (COF EOC PROD)

WorldWideView Rust data-source package for `arcgis.3d11fa010fe9.l0`.

ArcGIS FeatureServer layer 'StreamGaugesLive' from 'Live Stream Gauges'. Filtered for Stations in Fresno County - data from Esri aggregated livefeeds. Filtering, labeling & symbology modified. This layer will be replacing APHS (mature support) in Dec. 2023.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3d11fa010fe942eaafcce4a7a8c599af
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/Live_Stream_Gauges_v1/FeatureServer
- Layer: `StreamGaugesLive` (`esriGeometryPoint`)
- Owner: `COF_EOC_PROD`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
