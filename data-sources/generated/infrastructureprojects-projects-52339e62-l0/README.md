# Infrastructure Projects

WorldWideView Rust data-source package for `arcgis.52339e625bd5.l0`.

ArcGIS FeatureServer layer 'Projects' from 'InfrastructureProjects'. A feature layer used to store infrastructure projects.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=52339e625bd54bfb95d006cae7b067d5
- Service: https://services8.arcgis.com/P1zLi6wBzyvJx50I/arcgis/rest/services/InfrastructureProjects_1de3a30ae8a746d38b25be90313537f1/FeatureServer
- Layer: `Projects` (`esriGeometryPolygon`)
- Owner: `PWCityofFateGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
