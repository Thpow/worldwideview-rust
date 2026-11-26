# Citizen Problems dashboard — Citizen Problems

WorldWideView Rust data-source package for `arcgis.725c5263deda.l0`.

ArcGIS FeatureServer layer 'Citizen Problems' from 'CitizenProblems_dashboard'. A feature layer view used to monitor reports of non-emergency problems reported by general public through focused citizen engagement applications.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=725c5263deda4d0597a1bf4802fdc1ce
- Service: https://services5.arcgis.com/QfFJJU2FARaLlY26/arcgis/rest/services/CitizenProblems_dashboard/FeatureServer
- Layer: `Citizen Problems` (`esriGeometryPoint`)
- Owner: `cowgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
