# combined risk — Stream Gauge StationID Study Clip

WorldWideView Rust data-source package for `arcgis.49797d581862.l0`.

ArcGIS FeatureServer layer 'Stream_Gauge_StationID_Study_Clip' from 'combined risk_WFL1'. (0.33*flash flood count) + (0.33*nearest distance to stream gauge)+(0.33*SoVI Georgia Value)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=49797d5818624f0387a215be8db73c35
- Service: https://services2.arcgis.com/PYn6bWCjT6bhw1z3/arcgis/rest/services/combined_risk_WFL1/FeatureServer
- Layer: `Stream_Gauge_StationID_Study_Clip` (`esriGeometryPoint`)
- Owner: `lmn09746_USG`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
