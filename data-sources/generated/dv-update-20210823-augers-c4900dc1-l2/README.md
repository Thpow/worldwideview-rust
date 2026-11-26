# Augers

WorldWideView Rust data-source package for `arcgis.c4900dc1384a.l2`.

ArcGIS FeatureServer layer 'Augers' from 'DV Update 20210823'. Coral Gables Drainage Verification

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c4900dc1384a41d0998b8d6471296aa3
- Service: https://services6.arcgis.com/CHdT8mfx1lPMw07R/arcgis/rest/services/DV_Update_20210823/FeatureServer
- Layer: `Augers` (`esriGeometryPoint`)
- Owner: `STANLEYDAVID300`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
