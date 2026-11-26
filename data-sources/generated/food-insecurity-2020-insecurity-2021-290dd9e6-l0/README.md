# Food Insecurity 2020 — Insecurity 2021

WorldWideView Rust data-source package for `arcgis.290dd9e6c37e.l0`.

ArcGIS FeatureServer layer 'Insecurity_2021' from 'Food_Insecurity_2020'. Projections of Food Insecurity Percentages in Virginia as of 2021

- ArcGIS item: https://www.arcgis.com/home/item.html?id=290dd9e6c37e4a81b3496d89e4b17fc7
- Service: https://services8.arcgis.com/0xEpEhgj2AqvWPLe/arcgis/rest/services/Food_Insecurity_2020/FeatureServer
- Layer: `Insecurity_2021` (`esriGeometryPolygon`)
- Owner: `FeedVA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
