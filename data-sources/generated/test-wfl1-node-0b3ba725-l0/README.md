# Test — Node

WorldWideView Rust data-source package for `arcgis.0b3ba72557ac.l0`.

ArcGIS FeatureServer layer 'Node' from 'Test_WFL1'. Google Earth Satellite basemap in CRS WGS 84 / Pseudo-Mercator (EPSG:3857).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0b3ba72557ac44bc9a5206564095fa9a
- Service: https://services8.arcgis.com/JM4RHxw5wMBbHYfE/arcgis/rest/services/Test_WFL1/FeatureServer
- Layer: `Node` (`esriGeometryPoint`)
- Owner: `JeffLSSI`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
