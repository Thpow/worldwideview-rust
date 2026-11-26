# GIS Snail Survey Final Project — SurveyPlots

WorldWideView Rust data-source package for `arcgis.19cc31439d6d.l0`.

ArcGIS FeatureServer layer 'SurveyPlots' from 'GIS Snail Survey Final Project'. A land snail plot survey of the East Pinnacle trail in Berea KY over April, 2024. Data recorded of each one square meter plot includes no. genera, no. individuals, soil moisture, no. unidentified individuals, and date.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=19cc31439d6d4f41be0d98b6c2217c77
- Service: https://services.arcgis.com/fB5wYpMxZbNAkYG7/arcgis/rest/services/EastPinnaclesSnailSurvey2024/FeatureServer
- Layer: `SurveyPlots` (`esriGeometryPoint`)
- Owner: `wakine_berea`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
