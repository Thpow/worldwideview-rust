# 過去3日間の土砂災害警戒区域分布 — Landslide Alert Info latest polygons

WorldWideView Rust data-source package for `arcgis.e8411310f37c.l0`.

ArcGIS FeatureServer layer 'Landslide_Alert_Info_latest_polygons' from '過去3日間の土砂災害警戒区域分布'. このサービスは過去3日間の大雨警報に伴う土砂災害の危険区域をポリゴンとして示しており、防災対策や避難計画に活用できます。

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e8411310f37c456a8ab7ea2724fcad42
- Service: https://services.arcgis.com/VZFBz62gxB8VrbIS/arcgis/rest/services/Landslide_Alert_Info_latest_b3253/FeatureServer
- Layer: `Landslide_Alert_Info_latest_polygons` (`esriGeometryPolygon`)
- Owner: `NIED_CRS@bosai`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
