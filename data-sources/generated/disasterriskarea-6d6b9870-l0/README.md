# Disaster Risk Area — 災害危険区域データ

WorldWideView Rust data-source package for `arcgis.6d6b98703e8e.l0`.

ArcGIS FeatureServer layer '災害危険区域データ' from 'DisasterRiskArea'. 国土数値情報 災害危険区域データ（令和３年７月時点）です。

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6d6b98703e8e40229b6d02d3c286623b
- Service: https://services.arcgis.com/wlVTGRSYTzAbjjiC/arcgis/rest/services/HazardArea/FeatureServer
- Layer: `災害危険区域データ` (`esriGeometryPolygon`)
- Owner: `Esri_JP_Content`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
