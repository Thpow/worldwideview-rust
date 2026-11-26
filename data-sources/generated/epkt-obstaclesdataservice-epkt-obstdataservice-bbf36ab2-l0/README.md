# EPKT Obstacles Data Service — EPKT obst Data Service

WorldWideView Rust data-source package for `arcgis.bbf36ab2c8e8.l0`.

ArcGIS FeatureServer layer 'EPKT_obstDataService' from 'EPKT_ObstaclesDataService'. Data represents aeronautical obstacles in the vicinity of the EPKT airport in accordance with chapter AD 2.10 of AIP. Obstacle data current on 2015-03-31

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bbf36ab2c8e84a3692bbeae299dafe3e
- Service: https://services.arcgis.com/cqaIQEE6sk78TLdG/arcgis/rest/services/EPKT_ObstaclesDataService/FeatureServer
- Layer: `EPKT_obstDataService` (`esriGeometryPoint`)
- Owner: `ULC_CAA_PL`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
