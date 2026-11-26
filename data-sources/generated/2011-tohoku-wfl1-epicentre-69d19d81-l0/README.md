# 2011 Tohoku — Epicentre

WorldWideView Rust data-source package for `arcgis.69d19d81e843.l0`.

ArcGIS FeatureServer layer 'Epicentre' from '2011 Tohoku_WFL1'. This map presents some effects of the 2011 Tohoku earthquake in terms of tsunami wave heights, causalities in affected prefectures, evacuation movement and the restricted area from nuclear power plant

- ArcGIS item: https://www.arcgis.com/home/item.html?id=69d19d81e8434929bafe47957b86c588
- Service: https://services5.arcgis.com/XqaKEQIgV03geG0E/arcgis/rest/services/2011_Tohoku_WFL1/FeatureServer
- Layer: `Epicentre` (`esriGeometryPoint`)
- Owner: `GY_admin7`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
