# Railroad2025 — Railway ksj

WorldWideView Rust data-source package for `arcgis.1c3b0c964e0f.l0`.

ArcGIS FeatureServer layer 'Railway_ksj' from 'Railroad2025'. 国土数値情報 2025 年 鉄道データ（令和 7 年度）です。

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1c3b0c964e0f4450b116c39c0cf259a6
- Service: https://services.arcgis.com/wlVTGRSYTzAbjjiC/arcgis/rest/services/RailroadSection/FeatureServer
- Layer: `Railway_ksj` (`esriGeometryPolyline`)
- Owner: `Esri_JP_Content`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
