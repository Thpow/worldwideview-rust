# Maritime Ports PK — Environmental Inspection

WorldWideView Rust data-source package for `arcgis.7c5520141760.l1`.

ArcGIS FeatureServer layer 'Environmental Inspection' from 'Maritime Ports web map_PK_WFL1'. Web map showing port infrastructure and facilities based on the Maritime Ports Data Model, published for MSDI visualization and discovery. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7c55201417604fdc8d8d0d35e526e263
- Service: https://services2.arcgis.com/p9kdkXEBKa61zG6O/arcgis/rest/services/Maritime_Ports_web_map_PK_WFL1/FeatureServer
- Layer: `Environmental Inspection` (`esriGeometryPoint`)
- Owner: `paulinak.info.kursus`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
