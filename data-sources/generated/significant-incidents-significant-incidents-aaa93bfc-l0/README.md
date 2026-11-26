# Significant Incidents

WorldWideView Rust data-source package for `arcgis.aaa93bfca576.l0`.

ArcGIS FeatureServer layer 'Significant_Incidents' from 'Significant_Incidents'. A layer created from the WFIGS Current Wildfire Incidents & resource data. A variety of spatially related data is also included.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=aaa93bfca576413ca167cf9aacf99197
- Service: https://services3.arcgis.com/T4QMspbfLg3qTGWY/arcgis/rest/services/Emerging_Incidents/FeatureServer
- Layer: `Significant_Incidents` (`esriGeometryPoint`)
- Owner: `BLM_NIFC_Authoritative`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
