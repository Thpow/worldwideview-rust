# NCDOT AADT Traffic Segmentation — NCDOT AADT Stations

WorldWideView Rust data-source package for `arcgis.d3942c0f41d0.l0`.

ArcGIS FeatureServer layer 'NCDOT_AADT_Stations' from 'NCDOT AADT Traffic Segmentation'. The NCDOT AADT Traffic Segmentation feature layer service provides a representation of traffic segments associated with the collection of traffic volume and/or vehicle classification data that has been collected or generated from a station point and associated with a segment of estimated length.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d3942c0f41d0412aa063016fe7542f4d
- Service: https://services.arcgis.com/NuWFvHYDMVmmxMeM/arcgis/rest/services/NCDOT_AADT_Traffic_Segmentation/FeatureServer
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
