# Cirques, (Britice glacial landforms) — cirques project

WorldWideView Rust data-source package for `arcgis.451e5a47db01.l0`.

ArcGIS FeatureServer layer 'cirques_project' from 'Cirques, (BRITICE glacial landforms)'. This dataset summarises the location of Cirques in the UK. Cirques are glacially-eroded armchair shaped hollows incised into mountains. Also known as corries in Scotland or cwms in Wales. This dataset was published in 2017 and summarises all historic studies of cirques in the UK. For more information refer to the Britice website: https://sheffield.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=451e5a47db01423b8454be834b35c5c9
- Service: https://services2.arcgis.com/Dn40vzt2R38VJsSS/arcgis/rest/services/cirques_project12/FeatureServer
- Layer: `cirques_project` (`esriGeometryPolygon`)
- Owner: `Britice`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
