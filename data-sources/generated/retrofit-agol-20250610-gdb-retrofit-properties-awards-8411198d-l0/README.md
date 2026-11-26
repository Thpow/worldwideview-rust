# Retrofit Properties Awards

WorldWideView Rust data-source package for `arcgis.8411198d3835.l0`.

ArcGIS FeatureServer layer 'Retrofit_Properties_Awards' from 'Retrofit_AGOL_20250610_gdb'. Properties included in grant awards (in Rounds 1-3) and eligible for awards (in Round 4) of MBI's Residential Retrofit program.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8411198d38354184af45cb35207f95fa
- Service: https://services6.arcgis.com/FfXcfzaZUQfAzkvt/arcgis/rest/services/Retrofit_AGOL_20250610_gdb/FeatureServer
- Layer: `Retrofit_Properties_Awards` (`esriGeometryPoint`)
- Owner: `mbiadmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
