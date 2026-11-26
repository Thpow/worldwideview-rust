# School Districts (cullen-waynecty.gis)

WorldWideView Rust data-source package for `arcgis.d3650a8d6c89.l0`.

ArcGIS FeatureServer layer 'school_districts' from 'School Districts'. Overlay of school district boundaries. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d3650a8d6c894fce9f14e7cb3e5a07c0
- Service: https://services1.arcgis.com/VMKRr2Ecl6EFwJpm/arcgis/rest/services/School_Districts/FeatureServer
- Layer: `school_districts` (`esriGeometryPolygon`)
- Owner: `cullen-waynecty.gis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
