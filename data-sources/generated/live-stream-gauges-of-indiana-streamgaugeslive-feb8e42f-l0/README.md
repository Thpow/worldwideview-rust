# Live Stream Gauges of Indiana — Stream Gauges Live

WorldWideView Rust data-source package for `arcgis.feb8e42f4eb8.l0`.

ArcGIS FeatureServer layer 'StreamGaugesLive' from 'Live Stream Gauges of Indiana'. Stream gauge observations of stage height and discharge contributed by the GIS community.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=feb8e42f4eb84801b45157f64bc470b2
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/Live_Stream_Gauges_v1/FeatureServer
- Layer: `StreamGaugesLive` (`esriGeometryPoint`)
- Owner: `IndianaMap`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
