# DSNY Districts (open data) — DSNY district

WorldWideView Rust data-source package for `arcgis.01582b48646f.l0`.

ArcGIS FeatureServer layer 'DSNY district' from 'DSNY Districts (open data)'. The boundary dataset of DSNY's districts for collection (refuse, recycling, and organics), cleaning, and snow operations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=01582b48646f415e993fbb39882bc0f3
- Service: https://services.arcgis.com/uKN48PkxmWiqJM9q/arcgis/rest/services/DSNY_Districts_OFFICIAL/FeatureServer
- Layer: `DSNY district` (`esriGeometryPolygon`)
- Owner: `DSNY_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
