# Boundary Airspace — Airspace Boundary

WorldWideView Rust data-source package for `arcgis.43c3912f7c3b.l0`.

ArcGIS FeatureServer layer 'Airspace_Boundary' from 'Boundary_Airspace'. Airspace Boundaries shown on the United States, Puerto Rico, and Virgin Islands’ aeronautical charts.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=43c3912f7c3b40958594bd4ec5954cbb
- Service: https://services6.arcgis.com/ssFJjBXIUyZDrSYZ/arcgis/rest/services/Boundary_Airspace/FeatureServer
- Layer: `Airspace_Boundary` (`esriGeometryPolygon`)
- Owner: `matt_viridon`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
