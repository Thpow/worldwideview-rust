# Special Spray/Treatment Application (VIEW) — Drone Treatment Points

WorldWideView Rust data-source package for `arcgis.1f1f3c78da6e.l0`.

ArcGIS FeatureServer layer 'Drone_Treatment_Points' from 'Special Spray/Treatment Application (VIEW)'. Read-only point locations for mosquito control drone and other special spray or treatment applications, with notes and edit history for operational use.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1f1f3c78da6e4f57b126946f4fb891ec
- Service: https://services2.arcgis.com/zfDSLldsAGQfwUz9/arcgis/rest/services/Drone_Treatment_Editing_Points_(View)/FeatureServer
- Layer: `Drone_Treatment_Points` (`esriGeometryPoint`)
- Owner: `mosquito.control.bcbocc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
