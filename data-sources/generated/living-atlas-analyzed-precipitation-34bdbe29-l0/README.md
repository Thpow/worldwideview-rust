# 解析雨量 (Living Atlas 版) / Analyzed Precipitation — 解析雨量

WorldWideView Rust data-source package for `arcgis.34bdbe294ab2.l0`.

ArcGIS FeatureServer layer '解析雨量' from '解析雨量 (Living Atlas 版) / Analyzed Precipitation'. 1 時間降水量を表す「解析雨量」レイヤーです。データは約 1 時間間隔で更新され、気象オンラインサービス (ゲヒルン版) の一部データを基に作成されています。 This layer represents one-hour accumulated Radar/Rain Gauge–Analyzed Precipitation. The data are updated at approximately one-hour intervals.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=34bdbe294ab242c4923a57c1e15ab2e6
- Service: https://services8.arcgis.com/y3hDMlmip8vWOi7N/arcgis/rest/services/rain_analysis_la_view/FeatureServer
- Layer: `解析雨量` (`esriGeometryPolygon`)
- Owner: `onlinesuite2_admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
