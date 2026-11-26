# Buildings PingreePark — Buildings Project

WorldWideView Rust data-source package for `arcgis.36625116bba1.l0`.

ArcGIS FeatureServer layer 'Buildings_Project' from 'Buildings_PingreePark'. With the goal to increase the coverage of building footprint data available as open data for OpenStreetMap and humanitarian efforts, Microsoft has released...

- ArcGIS item: https://www.arcgis.com/home/item.html?id=36625116bba14f8ca7c950c33dd3d1be
- Service: https://services1.arcgis.com/KNdRU5cN6ENqCTjk/arcgis/rest/services/Buildings_PingreePark/FeatureServer
- Layer: `Buildings_Project` (`esriGeometryPolygon`)
- Owner: `jlc4_CSUrams8`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
