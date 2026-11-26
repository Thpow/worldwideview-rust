# Pending Boundary Airspace — Pending Airspace Boundary

WorldWideView Rust data-source package for `arcgis.df406338a05f.l0`.

ArcGIS FeatureServer layer 'Pending_Airspace_Boundary' from 'Pending_Boundary_Airspace'. Airspace Boundaries shown on the United States, Puerto Rico, and Virgin Islands’ aeronautical charts.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=df406338a05f4c259c9bd84699658293
- Service: https://services6.arcgis.com/ssFJjBXIUyZDrSYZ/arcgis/rest/services/Pending_Boundary_Airspace/FeatureServer
- Layer: `Pending_Airspace_Boundary` (`esriGeometryPolygon`)
- Owner: `AeronauticalInformationServices_FAA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
