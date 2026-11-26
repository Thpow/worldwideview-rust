# NC General Map — NC Counties

WorldWideView Rust data-source package for `arcgis.aeea5d1ff6ea.l0`.

ArcGIS FeatureServer layer 'NC Counties' from 'NC_General_Map'. Geospatial data service providing information about NC_General_Map.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=aeea5d1ff6ea467c8867a97f816675d7
- Service: https://services5.arcgis.com/FmxVFcLfGZgh8t6m/arcgis/rest/services/NC_General_Map/FeatureServer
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
