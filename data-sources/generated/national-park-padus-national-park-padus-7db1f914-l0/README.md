# National park (PADUS)

WorldWideView Rust data-source package for `arcgis.7db1f914fcfc.l0`.

ArcGIS FeatureServer layer 'National_park_(PADUS)' from 'National park (PADUS)'. The PAD-US geodatabase was originally developed to organize and assess the management status (i.e. apply 'GAP Status Code') of elements of biodiversity protection by identifying species and plant communities not adequately represented in existing conservation lands ( https://www.usgs.gov/core-science-systems/science-analytics-and-synthesis/gap ). I

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7db1f914fcfc45f58696e0eb4ba35ee3
- Service: https://services9.arcgis.com/90v9hhDSTUTen7c9/arcgis/rest/services/National_park_(PADUS)/FeatureServer
- Layer: `National_park_(PADUS)` (`esriGeometryPolygon`)
- Owner: `sviars@americanrivers.org_Amrivers`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
