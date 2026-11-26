# Monitoring Sites

WorldWideView Rust data-source package for `arcgis.942c66caac6e.l42`.

ArcGIS FeatureServer layer 'Monitoring Sites' from 'WQI_Rainfall_2022_2023'. WQI Rainfall 2022-2023

- ArcGIS item: https://www.arcgis.com/home/item.html?id=942c66caac6e492586e2bc387901562e
- Service: https://services1.arcgis.com/HrMiNYsSqqPpLTDE/arcgis/rest/services/WQI_Rainfall_2022_2023_WFL1/FeatureServer
- Layer: `Monitoring Sites` (`esriGeometryPoint`)
- Owner: `wqi_qgsp`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
