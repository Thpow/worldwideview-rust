# Oshawa Wards and Polls (Public) — Polling Places

WorldWideView Rust data-source package for `arcgis.c0b97774dbe2.l0`.

ArcGIS FeatureServer layer 'Polling Places' from 'Oshawa Wards and Polls (Public)'. The geographic extent of a territorial subdivision for electing members to a legislative body along with precinct and polling places.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c0b97774dbe24222814a8c68c20923c8
- Service: https://services7.arcgis.com/qQGLFamV2KgdKsUa/arcgis/rest/services/Oshawa_Wards_and_Polls_(Public)/FeatureServer
- Layer: `Polling Places` (`esriGeometryPoint`)
- Owner: `City.of.Oshawa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
