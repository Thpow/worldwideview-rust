# Wildfire Aware Incident, Population, and Environment Enriched Layer (dev) — Wildfire Incidents

WorldWideView Rust data-source package for `arcgis.0caf71b7e80b.l0`.

ArcGIS FeatureServer layer 'Wildfire Incidents' from 'Wildfire Aware Incident, Population, and Environment Enriched Layer (dev)'. This layer, maintained for use in the Wildfire Aware application, provides a live feed of current wildfire locations and perimeters sourced from the USA Current Wildfires layer and enriched with summaries of key population and environment information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0caf71b7e80b4c1fa49e2e28a9c72c40
- Service: https://services.arcgis.com/jIL9msH9OI208GCb/arcgis/rest/services/Wildfire_aggregated_v1/FeatureServer
- Layer: `Wildfire Incidents` (`esriGeometryPoint`)
- Owner: `gespinoza_esri`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
