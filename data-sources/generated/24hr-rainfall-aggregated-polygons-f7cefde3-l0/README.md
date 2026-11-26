# 24hr rainfall — Aggregated Polygons

WorldWideView Rust data-source package for `arcgis.f7cefde3a219.l0`.

ArcGIS FeatureServer layer 'Aggregated Polygons' from '24hr_rainfall'. Feature layer generated from Aggregate Points

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f7cefde3a219480681347c3ee70d136f
- Service: https://services3.arcgis.com/J7ZFXmR8rSmQ3FGf/arcgis/rest/services/24hr_rainfall/FeatureServer
- Layer: `Aggregated Polygons` (`esriGeometryPolygon`)
- Owner: `irrigationgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
