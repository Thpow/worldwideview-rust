# Zoo Babies — centroid

WorldWideView Rust data-source package for `arcgis.44357c5b70d4.l0`.

ArcGIS FeatureServer layer 'centroid' from 'Zoo_Babies'. These are regions corresponding to the recent National Zoo births of animals in 2013/2014

- ArcGIS item: https://www.arcgis.com/home/item.html?id=44357c5b70d44ddb9b31a8a8d08cc62e
- Service: https://services.arcgis.com/nzS0F0zdNLvs7nc8/arcgis/rest/services/Zoo_Babies/FeatureServer
- Layer: `centroid` (`esriGeometryPoint`)
- Owner: `StoryMaps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
