# Infrastructure Projects Public — Infrastructure Projects

WorldWideView Rust data-source package for `arcgis.d208ae226b12.l7`.

ArcGIS FeatureServer layer 'InfrastructureProjects' from 'Infrastructure Projects Public'. A feature layer of Infrastructure projects identified by project leads responsible for maintenance and improvement of public infrastructure.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d208ae226b1244b9b08adeb14a26d2c9
- Service: https://services.arcgis.com/fX5IGselyy1TirdY/arcgis/rest/services/InfrastructureProjects_Public/FeatureServer
- Layer: `InfrastructureProjects` (`esriGeometryPolygon`)
- Owner: `MatSuBorough`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
