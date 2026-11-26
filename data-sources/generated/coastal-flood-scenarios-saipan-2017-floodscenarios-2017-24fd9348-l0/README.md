# Coastal Flood Scenarios - Saipan (2017) — Flood Scenarios 2017

WorldWideView Rust data-source package for `arcgis.24fd9348da9e.l0`.

ArcGIS FeatureServer layer 'FloodScenarios_2017' from 'Coastal Flood Scenarios - Saipan (2017)'. Six coastal flooding scenarios for the island of Saipan, CNMI were mapped using NOAA's 2017 sea level trends analysis and estimates of 100-year recurrence sea level extremes for Saipan Harbor. The scenario, SLR50_OND_TY, is adopted by the CNMI.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=24fd9348da9e44dfa29d6ec8625b18fb
- Service: https://services.arcgis.com/qchgHH9IIeiivY5M/arcgis/rest/services/Coastal_Flood_Scenarios_Saipan_2017/FeatureServer
- Layer: `FloodScenarios_2017` (`esriGeometryPolygon`)
- Owner: `CRMOGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
