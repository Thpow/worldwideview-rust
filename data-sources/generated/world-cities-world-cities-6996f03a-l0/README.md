# World Cities: World_Cities

WorldWideView Rust data-source package for `arcgis.6996f03a1b36.l0`.

ArcGIS FeatureServer layer 'World_Cities' from 'World Cities'. This world cities layer presents the locations of many cities of the world.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6996f03a1b364dbab4008d99380370ed
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/World_Cities/FeatureServer
- Layer: `World_Cities` (`esriGeometryPoint`)
- Owner: `esri_dm`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
