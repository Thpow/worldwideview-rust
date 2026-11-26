# EPA Air Facility Registry Service (ICIS-Air) — FRS Interests AIR

WorldWideView Rust data-source package for `arcgis.2ec5c12c263c.l0`.

ArcGIS FeatureServer layer 'FRS_INTERESTS_AIR' from 'EPA Air Facility Registry Service (ICIS-Air)'. Comprehensive data on U.S. stationary air pollution sources regulated by the EPA's Integrated Compliance Information System for Air (ICIS-Air). The service is refreshed weekly.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2ec5c12c263c45b9a800f48666bdf4f2
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/FRS_INTERESTS_AIR/FeatureServer
- Layer: `FRS_INTERESTS_AIR` (`esriGeometryPoint`)
- Owner: `EPA_GEO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
