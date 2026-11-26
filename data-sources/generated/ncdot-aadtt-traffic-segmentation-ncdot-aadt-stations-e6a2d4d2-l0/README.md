# NCDOT AADTT Traffic Segmentation — NCDOT AADT Stations

WorldWideView Rust data-source package for `arcgis.e6a2d4d2bf9f.l0`.

ArcGIS FeatureServer layer 'NCDOT_AADT_Stations' from 'NCDOT_AADTT_Traffic_Segmentation'. Average Annual Daily Traffic Map Statistics

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e6a2d4d2bf9f4c6c814e0fe92e7d17b8
- Service: https://services.arcgis.com/NuWFvHYDMVmmxMeM/arcgis/rest/services/NCDOT_AADTT_Traffic_Segmentation/FeatureServer
- Layer: `NCDOT_AADT_Stations` (`esriGeometryPoint`)
- Owner: `TrafficSurvey.NCDOT.GOV`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
