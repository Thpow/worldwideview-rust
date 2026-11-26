# arcfy2021 — Distressed Areas, FY 2021

WorldWideView Rust data-source package for `arcgis.8ebb665c985a.l0`.

ArcGIS FeatureServer layer 'Distressed Areas, FY 2021' from 'arcfy2021'. ARC's economic status designation for counties and census tracts in the Appalachian Region for fiscal year 2021.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8ebb665c985a419ab5622e0fe2b2225c
- Service: https://services.arcgis.com/nkunl3y8FDxPkXDl/arcgis/rest/services/arcfy2021/FeatureServer
- Layer: `Distressed Areas, FY 2021` (`esriGeometryPolygon`)
- Owner: `kwitt_arcgov`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
