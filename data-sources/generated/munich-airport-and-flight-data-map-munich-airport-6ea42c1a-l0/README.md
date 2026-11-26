# Munich Airport and Flight Data Map — Munich Airport

WorldWideView Rust data-source package for `arcgis.6ea42c1a8e0b.l0`.

ArcGIS FeatureServer layer 'Munich Airport' from 'Munich Airport and Flight Data Map'. This service provides spatial and flight data focused on Munich Airport, featuring airport details, flight paths, detailed flight points, and frequency tables to support aviation analysis around Munich.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6ea42c1a8e0b45129107e736e2512f88
- Service: https://services5.arcgis.com/62o2qANhRqripAuB/arcgis/rest/services/MunichFlightMap_WFL1/FeatureServer
- Layer: `Munich Airport` (`esriGeometryPoint`)
- Owner: `jweaver_AviationCharting`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
