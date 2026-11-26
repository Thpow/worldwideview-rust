# Infrastructure Projects (Local Gov Try It Live)

WorldWideView Rust data-source package for `arcgis.c8f2761d4814.l0`.

ArcGIS FeatureServer layer 'Projects' from 'InfrastructureProjects'. A feature layer used to store infrastructure projects.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c8f2761d4814496cbaff6aff8eee50b8
- Service: https://services6.arcgis.com/Pu6Fai10JE2L2xUd/arcgis/rest/services/InfrastructureProjects_bb7eeea407484108b9d1a49956d9a78c/FeatureServer
- Layer: `Projects` (`esriGeometryPolygon`)
- Owner: `LocalGovTryItLive`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
