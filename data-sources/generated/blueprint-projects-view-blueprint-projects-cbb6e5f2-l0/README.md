# Blueprint Projects View — Blueprint Projects

WorldWideView Rust data-source package for `arcgis.cbb6e5f2e04a.l0`.

ArcGIS FeatureServer layer 'Blueprint_Projects' from 'Blueprint Projects View'. A public view of the InfrastructureProjects layer used by public works personnel to review all funded capital projects and revise those projects as they make their way through the construction life cycle.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cbb6e5f2e04a4a1dba7ba6972a9d86a5
- Service: https://services.arcgis.com/ptvDyBs1KkcwzQNJ/arcgis/rest/services/InfrastructureProjects_allfundedprojects_c95602d2f4a04b25876903812f58aa6e/FeatureServer
- Layer: `Blueprint_Projects` (`esriGeometryPolygon`)
- Owner: `wetzelz`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
