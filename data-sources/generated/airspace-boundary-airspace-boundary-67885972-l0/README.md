# Airspace_Boundary: Airspace_Boundary

WorldWideView Rust data-source package for `arcgis.67885972e4e9.l0`.

ArcGIS FeatureServer layer 'Airspace_Boundary' from 'Airspace_Boundary'. Airspace Boundaries shown on the United States, Puerto Rico, and Virgin Islands’ aeronautical charts.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=67885972e4e940b2aa6d74024901c561
- Service: https://services6.arcgis.com/ssFJjBXIUyZDrSYZ/arcgis/rest/services/Boundary_Airspace/FeatureServer
- Layer: `Airspace_Boundary` (`esriGeometryPolygon`)
- Owner: `AeronauticalInformationServices_FAA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
