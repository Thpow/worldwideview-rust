# OK Map

WorldWideView Rust data-source package for `arcgis.1092ddf47c7a.l0`.

ArcGIS FeatureServer layer 'OK_01182018' from 'OK_Map'. Oil and gas shale wells and fault lines in Oklahoma.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1092ddf47c7a43cc8c50bc1dadf4d544
- Service: https://services.arcgis.com/jDGuO8tYggdCCnUJ/arcgis/rest/services/OK_Map/FeatureServer
- Layer: `OK_01182018` (`esriGeometryPoint`)
- Owner: `intern_ft`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
