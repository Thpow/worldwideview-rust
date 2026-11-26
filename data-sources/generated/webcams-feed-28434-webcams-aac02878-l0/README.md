# Webcams Feed — 28434 webcams

WorldWideView Rust data-source package for `arcgis.aac028786dbc.l0`.

ArcGIS FeatureServer layer '28434_webcams' from 'Webcams_Feed'.  We have access to a number of webcams throughout the Region to help monitor coast conditions, river levels and road access. They're also a handy tool for fishing and recreation. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=aac028786dbc4ac0aba898106825425f
- Service: https://services1.arcgis.com/VuN78wcRdq1Oj69W/arcgis/rest/services/Webcams_Feed/FeatureServer
- Layer: `28434_webcams` (`esriGeometryPoint`)
- Owner: `HorizonsRC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
