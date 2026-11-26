# Permitting Analysis App — Water Wells

WorldWideView Rust data-source package for `arcgis.5fb44e83d582.l0`.

ArcGIS FeatureServer layer 'Water Wells' from 'PermittingAnalysisApp'. This web map supports a demonstration application for analyzing CRM permit applications.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5fb44e83d582499296812404bb8d243f
- Service: https://services.arcgis.com/qchgHH9IIeiivY5M/arcgis/rest/services/PermittingAnalysisApp/FeatureServer
- Layer: `Water Wells` (`esriGeometryPoint`)
- Owner: `CRMOGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
