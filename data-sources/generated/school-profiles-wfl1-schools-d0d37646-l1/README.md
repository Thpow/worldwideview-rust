# School Profiles_WFL1: Schools

WorldWideView Rust data-source package for `arcgis.d0d376462e2a.l1`.

ArcGIS FeatureServer layer 'Schools' from 'School Profiles_WFL1'. Baltimore City Public Schools. Includes school information, school contacts, and school zone information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d0d376462e2a4dc2be493ba61649ca86
- Service: https://services3.arcgis.com/mbYrzb5fKcXcAMNi/arcgis/rest/services/School_Profiles_WFL1/FeatureServer
- Layer: `Schools` (`esriGeometryPoint`)
- Owner: `BSlobotsky`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
