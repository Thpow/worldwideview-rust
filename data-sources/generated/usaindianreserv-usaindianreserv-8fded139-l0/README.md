# USA Indian Reserv

WorldWideView Rust data-source package for `arcgis.8fded139728f.l0`.

ArcGIS FeatureServer layer 'USAIndianReserv' from 'USAIndianReserv'. The data are created to serve as base information for use in GIS systems for a variety of planning and analytical purposes. The use of this data for engineering work or to legally define reservation boundaries is prohibited. The intent of this coverage is to link its two components, the spatial, i.e. reservations with the non-spatial tribal entity 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8fded139728f48b3b374a5dbf41dd4ec
- Service: https://services.arcgis.com/8df8p0NlLFEShl0r/arcgis/rest/services/USAIndianReserv/FeatureServer
- Layer: `USAIndianReserv` (`esriGeometryPolygon`)
- Owner: `cgis_UMN`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
