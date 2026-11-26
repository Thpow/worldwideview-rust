# Development — Asset location

WorldWideView Rust data-source package for `arcgis.e0118d490e00.l1`.

ArcGIS FeatureServer layer 'Asset location' from 'Development Map Service V1_WFL1'. The main feature service for supporting the AoE Water dashboard.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e0118d490e004bd1aaf9c3b09330d0a3
- Service: https://services6.arcgis.com/y1XWkTmqCo8EaklW/arcgis/rest/services/Development_Map_Service_V1_WFL1/FeatureServer
- Layer: `Asset location` (`esriGeometryPoint`)
- Owner: `avery.hagerman@riotinto.com`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
