# Bus Stops — Transit Stops

WorldWideView Rust data-source package for `arcgis.9684474d787e.l0`.

ArcGIS FeatureServer layer 'Transit Stops' from 'Bus Stops'. Metro Bus and Campus Shuttle stops across campus

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9684474d787e4b45b08d9bba098cf7c3
- Service: https://services3.arcgis.com/21H3muniXm83m5hZ/arcgis/rest/services/BusStops/FeatureServer
- Layer: `Transit Stops` (`esriGeometryPoint`)
- Owner: `welchparker`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
