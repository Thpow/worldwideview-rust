# Wildfire Aware Incident, Population, and Environment Enriched Layer : Wildfire Incidents

WorldWideView Rust data-source package for `arcgis.8999e470a6d4.l0`.

ArcGIS FeatureServer layer 'Wildfire Incidents' from 'Wildfire Aware Incident, Population, and Environment Enriched Layer '. This layer, maintained for use in the Wildfire Aware application, provides a live feed of current wildfire locations and perimeters sourced from the USA Current Wildfires layer and enriched with summaries of key population and environment information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8999e470a6d4466db0950466d337d3d2
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/Wildfire_aggregated_v1/FeatureServer
- Layer: `Wildfire Incidents` (`esriGeometryPoint`)
- Owner: `esri_livefeeds2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
