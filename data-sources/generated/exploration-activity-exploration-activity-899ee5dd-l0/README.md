# Exploration Activity

WorldWideView Rust data-source package for `arcgis.899ee5ddc924.l0`.

ArcGIS FeatureServer layer 'Exploration Activity' from 'Exploration_Activity'. Points detailing mineral sector activity in Ontario. Information includes company, project, activity type and links to corporate news releases.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=899ee5ddc924493f9359a2fb15386a4c
- Service: https://services2.arcgis.com/zVN3OC2fz0Sgv7ip/arcgis/rest/services/Exploration_Activity/FeatureServer
- Layer: `Exploration Activity` (`esriGeometryPoint`)
- Owner: `dorlandge`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
