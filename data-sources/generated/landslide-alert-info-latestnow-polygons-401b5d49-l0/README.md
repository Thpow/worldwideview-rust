# 大雨警報に基づく土砂災害危険度分布情報 — Landslide Alert Info latestnow polygons

WorldWideView Rust data-source package for `arcgis.401b5d49b320.l0`.

ArcGIS FeatureServer layer 'Landslide_Alert_Info_latestnow_polygons' from '大雨警報に基づく土砂災害危険度分布情報'. 大雨警報に連動した土砂災害の危険度を表すポリゴン情報を提供し、最新の警報発令状況に基づく地域のリスク分布を迅速に把握できます。

- ArcGIS item: https://www.arcgis.com/home/item.html?id=401b5d49b3204aae8555cac855bb1a8e
- Service: https://services.arcgis.com/VZFBz62gxB8VrbIS/arcgis/rest/services/Landslide_Alert_Info_latestnow_f313b/FeatureServer
- Layer: `Landslide_Alert_Info_latestnow_polygons` (`esriGeometryPolygon`)
- Owner: `NIED_CRS@bosai`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
