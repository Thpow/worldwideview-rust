# Community Redevelopment Area

WorldWideView Rust data-source package for `arcgis.38d923b65095.l0`.

ArcGIS FeatureServer layer 'CommunityRedevelopmentArea' from 'Community Redevelopment Area'. A polygon feature class of the Miami-Dade County Community Redevelopment Areas (CRA).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=38d923b6509547f8bde102e621100b53
- Service: https://services.arcgis.com/8Pc9XBTAsYuxx9Ny/arcgis/rest/services/CommunityRedevelopmentArea_gdb/FeatureServer
- Layer: `CommunityRedevelopmentArea` (`esriGeometryPolygon`)
- Owner: `MDPublisher`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
