# WWLLN lightning strokes (points) with UTC time, residual, and station count

WorldWideView Rust data-source package for `arcgis.f41cc46343af.l0`.

ArcGIS FeatureServer layer 'WWLLN' from 'WWLLN'. WWLLN lightning strokes (points) with UTC time, residual, and station count. Updated hourly from WWLLN KMZ. Last feature layer update (UTC): 2026-11-25 08:05:02 UTC; origin: scheduled task in ArcGIS Notebooks

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f41cc46343af45a4a62b8bda5fb6cb0b
- Service: https://services1.arcgis.com/NnKqNaH4PHD8TC82/arcgis/rest/services/WWLLN_20260107_184250/FeatureServer
- Layer: `WWLLN` (`esriGeometryPoint`)
- Owner: `nathanenge`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
