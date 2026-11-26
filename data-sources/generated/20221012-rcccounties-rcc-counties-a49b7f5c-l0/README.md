# 20221012 RCCCounties

WorldWideView Rust data-source package for `arcgis.a49b7f5c7248.l0`.

ArcGIS FeatureServer layer 'RCC_Counties' from '20221012_RCCCounties'. Sioux City and Woodbury County RCC merged, with Woodbury becoming a satellite location under Sioux City

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a49b7f5c724845a6bf96cfb7c2446285
- Service: https://services2.arcgis.com/r6iFVcMJeA4kB4GC/arcgis/rest/services/20221012_RCCCounties/FeatureServer
- Layer: `RCC_Counties` (`esriGeometryPolygon`)
- Owner: `Meghan.Wierschke_iowadnr`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
