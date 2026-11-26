# Railways — Railway Station

WorldWideView Rust data-source package for `arcgis.b04fa3305f77.l0`.

ArcGIS FeatureServer layer 'RailwayStation' from 'Railways'. A map showing the railways of Sweden including stations 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b04fa3305f774097a8311246607b76fc
- Service: https://services9.arcgis.com/OnRnsyKWnyLAKiXH/arcgis/rest/services/RailroadNetwork/FeatureServer
- Layer: `RailwayStation` (`esriGeometryPoint`)
- Owner: `Business_Sweden`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
