# Woolwich Zoning 2024 — Site Specific

WorldWideView Rust data-source package for `arcgis.0b152eeb3fdc.l8`.

ArcGIS FeatureServer layer 'Site Specific' from 'Woolwich_Zoning_2024'. Zoning layers for Woolwich zoning by-law passed April 23, 2024.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0b152eeb3fdc4f8b873d1974581f8b94
- Service: https://services.arcgis.com/ExP11I9o3OS7Krz9/arcgis/rest/services/Woolwich_Zoning_2024/FeatureServer
- Layer: `Site Specific` (`esriGeometryPoint`)
- Owner: `latkinson_tow`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
