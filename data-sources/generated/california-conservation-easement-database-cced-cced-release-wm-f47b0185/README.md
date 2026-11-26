# California Conservation Easement Database (CCED) — CCED Release wm

WorldWideView Rust data-source package for `arcgis.f47b0185d140.l0`.

ArcGIS FeatureServer layer 'CCED_Release_wm' from 'California Conservation Easement Database (CCED)'. CCED 2026a. CCED is suitable for a wide range of planning, assessment, analysis, and display purposes. CCED should not be used as the basis for regulatory, legal, or other specific governmental actions. Read the CCED Data Disclaimer for more information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f47b0185d1404616b0804d4c80be1cee
- Service: https://services2.arcgis.com/Uq9r85Potqm3MfRV/arcgis/rest/services/CCED_wm/FeatureServer
- Layer: `CCED_Release_wm` (`esriGeometryPolygon`)
- Owner: `cdfwgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
