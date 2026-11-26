# Snow Plow Lines

WorldWideView Rust data-source package for `arcgis.61761e6807c3.l0`.

ArcGIS FeatureServer layer 'SnowPlowLines' from 'SnowPlowLines'. Feature Layer containing Main Snow Plow routes for the Department of Public Works (DPWs) - Sanitation.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=61761e6807c34aa08b8684f7e7310dad
- Service: https://services1.arcgis.com/5ly0cVV70qsN8Soc/arcgis/rest/services/SnowPlowLines/FeatureServer
- Layer: `SnowPlowLines` (`esriGeometryPolyline`)
- Owner: `scfedak@milwaukee.gov_mapMKEonline`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
