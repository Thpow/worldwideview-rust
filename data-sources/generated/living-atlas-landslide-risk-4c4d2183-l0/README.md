# 土砂災害の危険度分布 (Living Atlas 版) / Landslide Risk — 土砂災害の危険度分布

WorldWideView Rust data-source package for `arcgis.4c4d2183b930.l0`.

ArcGIS FeatureServer layer '土砂災害の危険度分布' from '土砂災害の危険度分布 (Living Atlas 版) / Landslide Risk'. 土砂災害発生の危険度を表す「土砂災害の危険度分布」レイヤーです。データは約 1 時間間隔で更新され、気象オンラインサービス (ゲヒルン版) の一部データを基に作成されています。危険度が無い場合、レイヤーは空になります。This layer represents the Landslide Risk Distribution, indicating the level of risk for landslide occurrence. The data are updated approximately every hour, and the layer is empty when no risk is indicated.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4c4d2183b9304da381353c50ec508789
- Service: https://services8.arcgis.com/y3hDMlmip8vWOi7N/arcgis/rest/services/landslide_la_view/FeatureServer
- Layer: `土砂災害の危険度分布` (`esriGeometryPolygon`)
- Owner: `onlinesuite2_admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
