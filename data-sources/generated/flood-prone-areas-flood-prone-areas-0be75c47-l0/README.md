# Flood Prone Areas

WorldWideView Rust data-source package for `arcgis.0be75c47bc1a.l0`.

ArcGIS FeatureServer layer 'Flood Prone Areas' from 'Flood Prone Areas'. Used across Council in areas such as stormwater design and management, hydraulic modelling, flood risk assessments, and for regulatory purposes. The layer is also included in property LIM (Land Information Memorandum) reports.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0be75c47bc1a4f28b9a7745a3eba5cbf
- Service: https://services1.arcgis.com/n4yPwebTjJCmXB6W/arcgis/rest/services/Flood_Prone_Areas/FeatureServer
- Layer: `Flood Prone Areas` (`esriGeometryPolygon`)
- Owner: `OpenDataUser`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
