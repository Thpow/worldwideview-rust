# 911 Map — Personl Care Facilities

WorldWideView Rust data-source package for `arcgis.e65a398ef9bc.l3`.

ArcGIS FeatureServer layer 'PersonlCareFacilities' from '911_Map'. Emergency Managment map used for planning

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e65a398ef9bc4fa39e81ceb7caf0f9de
- Service: https://services3.arcgis.com/SP47Tddf7RK32lBU/arcgis/rest/services/911_Map/FeatureServer
- Layer: `PersonlCareFacilities` (`esriGeometryPoint`)
- Owner: `dgalloway_BucksGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
