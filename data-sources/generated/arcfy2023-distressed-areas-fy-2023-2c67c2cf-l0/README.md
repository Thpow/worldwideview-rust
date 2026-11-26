# arcfy2023 — Distressed Areas, FY 2023

WorldWideView Rust data-source package for `arcgis.2c67c2cff876.l0`.

ArcGIS FeatureServer layer 'Distressed Areas, FY 2023' from 'arcfy2023'. ARC's economic status designation for counties and census tracts in the Appalachian Region for fiscal year 2023.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2c67c2cff8764754a669913677c71f2f
- Service: https://services.arcgis.com/nkunl3y8FDxPkXDl/arcgis/rest/services/arcfy2023/FeatureServer
- Layer: `Distressed Areas, FY 2023` (`esriGeometryPolygon`)
- Owner: `kwitt_arcgov`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
