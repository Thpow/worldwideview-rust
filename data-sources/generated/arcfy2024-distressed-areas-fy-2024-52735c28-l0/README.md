# arcfy2024 — Distressed Areas, FY 2024

WorldWideView Rust data-source package for `arcgis.52735c28e00d.l0`.

ArcGIS FeatureServer layer 'Distressed Areas, FY 2024' from 'arcfy2024'. ARC's economic status designation for counties and census tracts in the Appalachian Region for fiscal year 2024.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=52735c28e00d4520beab94a4b5dfa411
- Service: https://services.arcgis.com/nkunl3y8FDxPkXDl/arcgis/rest/services/arcfy2024/FeatureServer
- Layer: `Distressed Areas, FY 2024` (`esriGeometryPolygon`)
- Owner: `kwitt_arcgov`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
