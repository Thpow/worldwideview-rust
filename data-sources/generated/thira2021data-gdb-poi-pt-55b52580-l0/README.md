# Thira2021 Data — POI pt

WorldWideView Rust data-source package for `arcgis.55b5258041ec.l0`.

ArcGIS FeatureServer layer 'POI_pt' from 'Thira2021Data_gdb'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=55b5258041ec4988b33a5aefe2f4478c
- Service: https://services1.arcgis.com/wpJGOi6N4Rq5cqFv/arcgis/rest/services/Thira2021Data_gdb/FeatureServer
- Layer: `POI_pt` (`esriGeometryPoint`)
- Owner: `CountyCityPub`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
