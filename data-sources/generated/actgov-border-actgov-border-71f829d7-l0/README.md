# ACTGOV Border

WorldWideView Rust data-source package for `arcgis.71f829d78ce3.l0`.

ArcGIS FeatureServer layer 'ACTGOV_BORDER' from 'ACTGOV BORDER'. The boundary of the Australian Capital Territory.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=71f829d78ce34246ad8f71c684042c1d
- Service: https://services1.arcgis.com/E5n4f1VY84i0xSjy/arcgis/rest/services/ACTGOV_BORDER/FeatureServer
- Layer: `ACTGOV_BORDER` (`esriGeometryPolygon`)
- Owner: `ACTmapi`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
