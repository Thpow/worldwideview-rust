# Live Stream Gauges CUSEC Region — Stream Gauges Live

WorldWideView Rust data-source package for `arcgis.7242d45cc150.l0`.

ArcGIS FeatureServer layer 'StreamGaugesLive' from 'Live Stream Gauges_CUSEC Region'. Stream gauge observations in the CUSEC region, stage height and discharge contributed by the global GIS community.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7242d45cc1504531a2fa335c1fe3df14
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/Live_Stream_Gauges_v1/FeatureServer
- Layer: `StreamGaugesLive` (`esriGeometryPoint`)
- Owner: `CUSEC_RCOP`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
