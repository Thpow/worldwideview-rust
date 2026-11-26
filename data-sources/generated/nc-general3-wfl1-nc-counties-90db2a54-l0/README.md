# NC General3 — NC Counties

WorldWideView Rust data-source package for `arcgis.90db2a546686.l0`.

ArcGIS FeatureServer layer 'NC Counties' from 'NC_General3_WFL1'. Geospatial data service providing information about NC_General3_WFL1.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=90db2a5466864f819d7ea66731ec0281
- Service: https://services5.arcgis.com/FmxVFcLfGZgh8t6m/arcgis/rest/services/NC_General3_WFL1/FeatureServer
- Layer: `NC Counties` (`esriGeometryPolygon`)
- Owner: `cokoli2@AD.NCCU.EDU_DEEGSNCCU`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
