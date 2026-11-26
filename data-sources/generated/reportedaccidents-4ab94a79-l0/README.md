# 언론보도사고 — Reported Accidents

WorldWideView Rust data-source package for `arcgis.4ab94a79ea66.l0`.

ArcGIS FeatureServer layer 'ReportedAccidents' from '언론보도사고'. accidents collection by the people

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4ab94a79ea6646378d7070f1b6d27a0c
- Service: https://services7.arcgis.com/aopigSLPh2SnT3cX/arcgis/rest/services/accidents/FeatureServer
- Layer: `ReportedAccidents` (`esriGeometryPoint`)
- Owner: `youngqlee@kfpa.or.kr`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
