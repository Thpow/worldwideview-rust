# Sewer System — Manhole

WorldWideView Rust data-source package for `arcgis.d5aab1bb7823.l900209`.

ArcGIS FeatureServer layer 'Manhole' from 'Sewer System'. This dataset represents the sanitary sewer infrastructure for the City of Ruston. It was developed using Esri’s Sewer Data Management solution and is intended for general reference, asset management and planning purposes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d5aab1bb782349868aeb3caca235bc2d
- Service: https://services6.arcgis.com/tx6FZh3lAB9ctNb8/arcgis/rest/services/Sewer_System_497fd78d5ecc46c2b5bf9fa92290164e/FeatureServer
- Layer: `Manhole` (`esriGeometryPoint`)
- Owner: `RustonWAGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
