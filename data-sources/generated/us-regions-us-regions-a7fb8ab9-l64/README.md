# US Regions: US_Regions

WorldWideView Rust data-source package for `arcgis.a7fb8ab9ddb6.l64`.

ArcGIS FeatureServer layer 'US_Regions' from 'US Regions'. U.S. States (Generalized) provides 2010 U.S. Census demographic information, 2017 Census of Agriculture information, and generalized state boundaries to improve draw performance and be used effectively at a national level.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a7fb8ab9ddb64be7bd439723a1475ed0
- Service: https://services1.arcgis.com/SyUSN23vOoYdfLC8/arcgis/rest/services/US_Regions/FeatureServer
- Layer: `US_Regions` (`esriGeometryPolygon`)
- Owner: `Cullen.McGovern_USDAARS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
