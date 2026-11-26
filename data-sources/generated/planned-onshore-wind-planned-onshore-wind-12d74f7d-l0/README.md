# Planned onshore wind

WorldWideView Rust data-source package for `arcgis.12d74f7d8324.l0`.

ArcGIS FeatureServer layer 'planned_onshore_wind' from 'Planned_onshore_wind'. Location of planned onshore wind farms in Wales

- ArcGIS item: https://www.arcgis.com/home/item.html?id=12d74f7d832441469b747efd9a8cb01c
- Service: https://services1.arcgis.com/FQMgDfaSplXrXkUI/arcgis/rest/services/Planned_onshore_wind/FeatureServer
- Layer: `planned_onshore_wind` (`esriGeometryPoint`)
- Owner: `student.UWE`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
