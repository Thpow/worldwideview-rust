# Highway Traffic (All Years) — TraffOn2025 midpnt

WorldWideView Rust data-source package for `arcgis.21dc746fafbf.l0`.

ArcGIS FeatureServer layer 'TraffOn2025_midpnt' from 'Highway Traffic (All Years)'. This layer includes linear segments representing traffic volume including AADT (Annual Average Daily Traffic) and related fields from 1997 to current. In addition, a midpoint layer for labeling purposes is included for each year. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=21dc746fafbf41c8a898d31b414cc3ea
- Service: https://services.arcgis.com/yzB9WM8W0BO3Ql7d/arcgis/rest/services/TraffonAllYrs_gdb/FeatureServer
- Layer: `TraffOn2025_midpnt` (`esriGeometryPoint`)
- Owner: `ColoradoDOT_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
