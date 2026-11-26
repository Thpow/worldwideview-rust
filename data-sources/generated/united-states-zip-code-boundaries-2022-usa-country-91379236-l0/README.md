# United States ZIP Code Boundaries 2022 — USA Country

WorldWideView Rust data-source package for `arcgis.91379236cdca.l0`.

ArcGIS FeatureServer layer 'USA_Country' from 'United States ZIP Code Boundaries 2022'. United States ZIP Code Boundaries provides a 2023 boundary with a total population count. (Retiring)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=91379236cdca4fd88f3682283f63953e
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/USA_Boundaries_2022/FeatureServer
- Layer: `USA_Country` (`esriGeometryPolygon`)
- Owner: `esri_dm`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
