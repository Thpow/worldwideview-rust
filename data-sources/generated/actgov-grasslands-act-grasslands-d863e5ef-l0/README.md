# ACTGOV Grasslands — ACT Grasslands

WorldWideView Rust data-source package for `arcgis.d863e5ef8be1.l0`.

ArcGIS FeatureServer layer 'ACT Grasslands' from 'ACTGOV Grasslands'. This layer contains information on the current distribution of Natural Temperate Grassland, native grasslands and exotic grasslands in the ACT.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d863e5ef8be14610807ad3a172331750
- Service: https://services1.arcgis.com/E5n4f1VY84i0xSjy/arcgis/rest/services/ACTGOV_Grasslands/FeatureServer
- Layer: `ACT Grasslands` (`esriGeometryPolygon`)
- Owner: `environment_ACTGOV`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
