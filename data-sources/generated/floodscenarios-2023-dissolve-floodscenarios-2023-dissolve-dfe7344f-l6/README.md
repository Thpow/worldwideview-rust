# Flood Scenarios 2023 dissolve

WorldWideView Rust data-source package for `arcgis.dfe7344f8aa7.l6`.

ArcGIS FeatureServer layer 'FloodScenarios_2023_dissolve' from 'FloodScenarios_2023_dissolve'. Six coastal flooding scenarios for Saipan, Tinian, and Rota were mapped using NOAA's LiDAR data released in 2022. This approach was adapted from the geoprocessing steps involved in data preparation for NOAA's Sea Level Rise Viewer. The scenarios reflect 30, 50, and 75 year projections of sea level rise, as well as historically derived sea level ext

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dfe7344f8aa7467f9bbdd1b97279ee27
- Service: https://services.arcgis.com/qchgHH9IIeiivY5M/arcgis/rest/services/FloodScenarios_2023_dissolve/FeatureServer
- Layer: `FloodScenarios_2023_dissolve` (`esriGeometryPolygon`)
- Owner: `CRMOGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
