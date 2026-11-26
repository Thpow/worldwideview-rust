# Enterprise Zone

WorldWideView Rust data-source package for `arcgis.88e41dae89a8.l0`.

ArcGIS FeatureServer layer 'EnterpriseZone' from 'Enterprise Zone'. A polygon feature class of the Miami-Dade County Enterprise Zones.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=88e41dae89a843e29acc4a7ef3a88ce1
- Service: https://services.arcgis.com/8Pc9XBTAsYuxx9Ny/arcgis/rest/services/EnterpriseZone_gdb/FeatureServer
- Layer: `EnterpriseZone` (`esriGeometryPolygon`)
- Owner: `MDPublisher`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
