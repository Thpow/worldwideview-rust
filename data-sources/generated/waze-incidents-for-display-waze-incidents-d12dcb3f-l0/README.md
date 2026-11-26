# WAZE Incidents for Display — WAZE Incidents

WorldWideView Rust data-source package for `arcgis.d12dcb3fffa6.l0`.

ArcGIS FeatureServer layer 'WAZE_INCIDENTS' from 'WAZE Incidents for Display'. This is the WAZE incident points hosted feature VIEW that is being updated from the XML feed and SDE source feature class

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d12dcb3fffa64a60a45a7c47135d446c
- Service: https://services.arcgis.com/RmCCgQtiZLDCtblq/arcgis/rest/services/WAZE_Incidents_for_Display/FeatureServer
- Layer: `WAZE_INCIDENTS` (`esriGeometryPoint`)
- Owner: `OA_EOC_GIS_Unit`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
