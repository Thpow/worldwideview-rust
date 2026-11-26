# Data - Wildfire - Live - Polygon - Wildfire Aware Perimeters (Esri) — Wildfire Incidents

WorldWideView Rust data-source package for `arcgis.ed5f1fd28a59.l0`.

ArcGIS FeatureServer layer 'Wildfire Incidents' from 'Data - Wildfire - Live - Polygon - WildfireAware Perimeters (Esri)'. This layer, maintained for use in the Wildfire Aware application, provides a live feed of current wildfire locations and perimeters sourced from the USA Current Wildfires layer and enriched with summaries of key population and environment information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ed5f1fd28a594e4186ac3db87b4dc9ca
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/Wildfire_aggregated_v1/FeatureServer
- Layer: `Wildfire Incidents` (`esriGeometryPoint`)
- Owner: `FEMA_Region9_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
