# Environmental Health Hazard Index

WorldWideView Rust data-source package for `arcgis.c7e2c62560bd.l19`.

ArcGIS FeatureServer layer 'Environmental_Health_Hazard_Index' from 'Environmental Health Hazard Index'. The Environmental Health Hazard Exposure Index summarizes potential exposure to harmful toxins at a neighborhood level. Potential health hazards exposure is a linear combination of standardized EPA estimates of air quality carcinogenic, respiratory and neurological hazards with indexing census tracts.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c7e2c62560bd4a999f0e0b2f4cee2494
- Service: https://services.arcgis.com/VTyQ9soqVukalItT/arcgis/rest/services/Environmental_Health_Hazard_Index/FeatureServer
- Layer: `Environmental_Health_Hazard_Index` (`esriGeometryPolygon`)
- Owner: `HUD.Official.Content`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
