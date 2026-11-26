# Navaid Component

WorldWideView Rust data-source package for `arcgis.c9254c171b67.l0`.

ArcGIS FeatureServer layer 'NAVAID_Component' from 'NAVAID_Component'. The Navaid System Components seen on the United States, Puerto Rico, and Virgin Islands' aeronautical charts.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c9254c171b6741d3a5e494860761443a
- Service: https://services6.arcgis.com/ssFJjBXIUyZDrSYZ/arcgis/rest/services/NavaidComponents/FeatureServer
- Layer: `NAVAID_Component` (`esriGeometryPoint`)
- Owner: `AeronauticalInformationServices_FAA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
