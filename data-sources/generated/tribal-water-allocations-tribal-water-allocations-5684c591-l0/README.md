# Tribal Water Allocations

WorldWideView Rust data-source package for `arcgis.5684c591cc24.l0`.

ArcGIS FeatureServer layer 'Tribal_Water_Allocations' from 'Tribal_Water_Allocations'. Depiction of Arizona's tribal lands with information regarding water settlement status and allocations. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5684c591cc244066adcd00bf8d5e53b5
- Service: https://services3.arcgis.com/0OPQIK59PJJqLK0A/arcgis/rest/services/Tribal_Water_Allocations/FeatureServer
- Layer: `Tribal_Water_Allocations` (`esriGeometryPolygon`)
- Owner: `KylCenter`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
