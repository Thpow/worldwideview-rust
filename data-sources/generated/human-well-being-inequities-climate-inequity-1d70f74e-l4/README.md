# Human Well Being Inequities — Climate Inequity

WorldWideView Rust data-source package for `arcgis.1d70f74e64c2.l4`.

ArcGIS FeatureServer layer 'Climate Inequity' from 'Human Well Being Inequities'. Priority human communities (2010 US census tracts) that face inequitable human well-being. These priorities can be used to focus conservation efforts on social equity. We define priority communities as socially vulnerable (historically marginalized) communities that are facing at least 1 additional inequity in 4 possible categories: Climate change 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1d70f74e64c24c7c85edbbd550674f70
- Service: https://services1.arcgis.com/lDFzr3JyGEn5Eymu/arcgis/rest/services/Human_Well_Being_Inequities/FeatureServer
- Layer: `Climate Inequity` (`esriGeometryPolygon`)
- Owner: `GIS_Help_audubon`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
