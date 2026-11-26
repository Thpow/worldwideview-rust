# Wildfire Incidents and Perimeters in the United States — Current Incidents

WorldWideView Rust data-source package for `arcgis.7e5bd1bf0546.l0`.

ArcGIS FeatureServer layer 'Current_Incidents' from 'Wildfire Incidents and Perimeters in the United States'. Wildfires are unplanned fires that burn in natural areas, threaten the lives of humans and wildlife, and damage infrastructure. This layer shows wildfires that have burned within the past seven days in the United States.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7e5bd1bf054643dd8a133da49a927b1c
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/USA_Wildfires_v1/FeatureServer
- Layer: `Current_Incidents` (`esriGeometryPoint`)
- Owner: `mm.atlas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
