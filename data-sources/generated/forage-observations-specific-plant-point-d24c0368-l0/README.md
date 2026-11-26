# Forage Observations — Specific plant (point)

WorldWideView Rust data-source package for `arcgis.d24c03681511.l0`.

ArcGIS FeatureServer layer 'Specific plant (point)' from 'Forage Observations'. Collector map layer for Forage Observations. For example: green-up or emergence times, plants of note, etc...

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d24c0368151143768249cb17e01d1d76
- Service: https://services5.arcgis.com/m2G1HX6mtf0Iwoos/arcgis/rest/services/Forage_Observations/FeatureServer
- Layer: `Specific plant (point)` (`esriGeometryPoint`)
- Owner: `elijahg@stonebarnscenter.org`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
