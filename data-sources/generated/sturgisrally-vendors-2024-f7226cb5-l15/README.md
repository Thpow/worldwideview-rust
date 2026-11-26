# Sturgis Rally — Vendors 2024

WorldWideView Rust data-source package for `arcgis.f7226cb5c8d3.l15`.

ArcGIS FeatureServer layer 'Vendors 2024' from 'SturgisRally'. Vendor locations, parking restrictions, and more for the annual City of Sturgis Motorcycle Rally.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f7226cb5c8d34efca6ee99e47ea2f6f1
- Service: https://services3.arcgis.com/NbEEwwcVRO4AIaWE/arcgis/rest/services/Rally2017/FeatureServer
- Layer: `Vendors 2024` (`esriGeometryPoint`)
- Owner: `SturgisSDGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
