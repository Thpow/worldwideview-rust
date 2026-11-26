# Airports (Aeronautical Information Services FAA)

WorldWideView Rust data-source package for `arcgis.e747ab91a110.l0`.

ArcGIS FeatureServer layer 'Airports' from 'Airports'. Airports shown on the United States, Puerto Rico, and Virgin Islands' aeronautical charts.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e747ab91a11045e8b3f8a3efd093d3b5
- Service: https://services6.arcgis.com/ssFJjBXIUyZDrSYZ/arcgis/rest/services/US_Airport/FeatureServer
- Layer: `Airports` (`esriGeometryPoint`)
- Owner: `AeronauticalInformationServices_FAA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
