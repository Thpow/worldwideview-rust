# Farmlands — CA AGR FMMP Farmlnds

WorldWideView Rust data-source package for `arcgis.2d2dd7155b4f.l0`.

ArcGIS FeatureServer layer 'CA_AGR_FMMP_FARMLNDS' from 'Farmlands'. Assessment of agricultural land in Sonoma County based on soil quality, irrigation status, and current land use. This dataset represents a subset of statewide data developed by the USDA Important Farmland Mapping and Monitoring Program (FMMP) Ver 2022.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2d2dd7155b4f43c397c07bac637da58b
- Service: https://services1.arcgis.com/P5Mv5GY5S66M8Z1Q/arcgis/rest/services/Farmlands/FeatureServer
- Layer: `CA_AGR_FMMP_FARMLNDS` (`esriGeometryPolygon`)
- Owner: `sc_prmdgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
