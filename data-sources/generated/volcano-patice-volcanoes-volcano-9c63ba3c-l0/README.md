# Volcano (Patice Volcanoes) — Volcano

WorldWideView Rust data-source package for `arcgis.9c63ba3cb643.l0`.

ArcGIS FeatureServer layer 'Volcano' from 'Volcano (PATICE Volcanoes)'. Volcanoes are present along the Andean mountain chain as a result of the subduction of the continental plate under South America. They are important sources of tephra, and also form high points where glaciers can form.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9c63ba3cb6434db994e69c8dbefa24c5
- Service: https://services5.arcgis.com/AfAsr0V4hHFWm0h5/arcgis/rest/services/Volcano_(PATICE_Volcanoes)/FeatureServer
- Layer: `Volcano` (`esriGeometryPoint`)
- Owner: `Bethan.Davies`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
