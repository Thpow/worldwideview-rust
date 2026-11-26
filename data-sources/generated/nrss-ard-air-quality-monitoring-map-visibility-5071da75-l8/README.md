# NRSS ARD Air Quality Monitoring Map — Visibility

WorldWideView Rust data-source package for `arcgis.5071da75b2b8.l8`.

ArcGIS FeatureServer layer 'Visibility' from 'NRSS ARD Air Quality Monitoring Map'. This map shows air quality (ozone, visibility, particulate matter, nitrogen & sulfur, ammonia, and mercury) monitoring locations. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5071da75b2b84f3f9eefd392f25eb1aa
- Service: https://services1.arcgis.com/fBc8EJBxQRMcHlei/arcgis/rest/services/Air_Quality_Monitoring_Map_WFL1/FeatureServer
- Layer: `Visibility` (`esriGeometryPoint`)
- Owner: `KsienyaTaylor@nps.gov_nps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
