# Irish Planning Applications — Planning Application Points

WorldWideView Rust data-source package for `arcgis.8f69dffe2632.l0`.

ArcGIS FeatureServer layer 'Planning Application Points' from 'IrishPlanningApplications'. This dataset contains the merged Planning Registers of participating Irish Local Authorities and includes Planning Applications received since 2012.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8f69dffe26324ba3acc653cf6cb5cf8b
- Service: https://services.arcgis.com/NzlPQPKn5QF9v2US/arcgis/rest/services/IrishPlanningApplications/FeatureServer
- Layer: `Planning Application Points` (`esriGeometryPoint`)
- Owner: `esri_tsa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
