# Open Water for King County and Portions of Adjacent Counties: Open water for King County and portions of adjacent counti

WorldWideView Rust data-source package for `arcgis.2a4c88087139.l0`.

ArcGIS FeatureServer layer 'Open water for King County and portions of adjacent counties' from 'Open Water for King County and Portions of Adjacent Counties'. Cartographic and analysis of anthropic and natural open water features. The layer contains a RATE item which is set to CURRENT for this edition, indicating that only the most current (non-historic) water features are shown. Historic (changed) waterbody information can be found in WTRBDY_DET_AREA

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2a4c8808713946d8ac22e9b7b27b284f
- Service: https://services.arcgis.com/Ej0PsM5Aw677QF1W/arcgis/rest/services/WTRBDY_AREA_485/FeatureServer
- Layer: `Open water for King County and portions of adjacent counties` (`esriGeometryPolygon`)
- Owner: `KingCounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
