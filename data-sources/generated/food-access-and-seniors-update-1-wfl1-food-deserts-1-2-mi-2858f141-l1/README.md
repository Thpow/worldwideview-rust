# Food Access and Seniors Update 1 — Food Deserts (1/2 mi)

WorldWideView Rust data-source package for `arcgis.2858f1412580.l1`.

ArcGIS FeatureServer layer 'Food Deserts (1/2 mi)' from 'Food Access and Seniors Update 1_WFL1'. Several layers pertaining to food access, poverty, and senior citizens for analysis of needs in Cobb County by tract. Data sourced from the USDA and US Census. Update: cleaned up attributes and pop-ups, added LA and LILA for 1/2 mile stats.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2858f1412580495db9d75fbfd56812bc
- Service: https://services.arcgis.com/HYLRafMc4Ux6DA8c/arcgis/rest/services/Food_Access_and_Seniors_Update_1_WFL1/FeatureServer
- Layer: `Food Deserts (1/2 mi)` (`esriGeometryPolygon`)
- Owner: `CobbCountyCore`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
