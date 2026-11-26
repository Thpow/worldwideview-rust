# Debris Flow Predictions 15min 24mmh

WorldWideView Rust data-source package for `arcgis.53dd915d89d0.l0`.

ArcGIS FeatureServer layer 'thm2017_Basin_DFPredictions_15min_24mmh' from 'DebrisFlowPredictions_15min_24mmh'. The map above displays estimates of the likelihood of debris flow (in %), potential volume of debris flow (in m3), and combined relative debris flow hazard. These predictions are made at the scale of the drainage basin, and at the scale of the individual stream segment. Estimates of probability, volume, and combined hazard are based upon a design s

- ArcGIS item: https://www.arcgis.com/home/item.html?id=53dd915d89d0409abc9e8272e908844b
- Service: https://services.arcgis.com/AgwDJMQH12AGieWa/arcgis/rest/services/DebrisFlowPredictions_15min_24mmh/FeatureServer
- Layer: `thm2017_Basin_DFPredictions_15min_24mmh` (`esriGeometryPolygon`)
- Owner: `CVaillancourt_EsriMedia`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
