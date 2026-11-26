# LGA buffer: LGA buffer

WorldWideView Rust data-source package for `arcgis.b14c3363e36b.l0`.

ArcGIS FeatureServer layer 'LGA buffer' from 'LGA buffer'. The City of Sydney's local government area boundary symbolised with a buffer.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b14c3363e36b4ca9af59da5a239ce459
- Service: https://services1.arcgis.com/cNVyNtjGVZybOQWZ/arcgis/rest/services/LGA_Buffer/FeatureServer
- Layer: `LGA buffer` (`esriGeometryPolygon`)
- Owner: `CoS_SpatialSystems`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
