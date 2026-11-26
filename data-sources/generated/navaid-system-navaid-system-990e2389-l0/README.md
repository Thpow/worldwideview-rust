# Navaid System

WorldWideView Rust data-source package for `arcgis.990e238991b4.l0`.

ArcGIS FeatureServer layer 'NAVAID_System' from 'NAVAID_System'. Navaid System of the United States, Puerto Rico, and Virgin Island’s aeronautical charts.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=990e238991b44dd08af27d7b43e70b92
- Service: https://services6.arcgis.com/ssFJjBXIUyZDrSYZ/arcgis/rest/services/NAVAIDSystem/FeatureServer
- Layer: `NAVAID_System` (`esriGeometryPoint`)
- Owner: `AeronauticalInformationServices_FAA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
