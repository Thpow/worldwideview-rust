# ops grants service areas

WorldWideView Rust data-source package for `arcgis.37fd63d13763.l0`.

ArcGIS FeatureServer layer 'ops_grants_service_areas' from 'ops_grants_service_areas'. Service areas for Office of Public Safety anti-violence and overdose prevention grants based off of ZIP codes where the programs opperate.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=37fd63d137634b3bbe7e0d87999c147a
- Service: https://services.arcgis.com/fLeGjb7u4uXqeF9q/arcgis/rest/services/ops_grants_service_areas/FeatureServer
- Layer: `ops_grants_service_areas` (`esriGeometryPolygon`)
- Owner: `maps.phl.data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
