# ACTGOV Soil Landscapes — ACT Soil Landscapes

WorldWideView Rust data-source package for `arcgis.8f1a0df6af98.l0`.

ArcGIS FeatureServer layer 'ACT Soil Landscapes' from 'ACTGOV Soil Landscapes'. Soil and Land Resources of the Australian Capital Territory (ACT). 55 soil landscape map units have been described for the ACT. Each unit is an inventory of soil and landscape information with relatively uniform land management requirements, allowing major soil and landscape qualities and constraints to be identified.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8f1a0df6af98403a91344263ab9cc747
- Service: https://services1.arcgis.com/E5n4f1VY84i0xSjy/arcgis/rest/services/ACTGOV_Soil_Landscapes/FeatureServer
- Layer: `ACT Soil Landscapes` (`esriGeometryPolygon`)
- Owner: `environment_ACTGOV`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
