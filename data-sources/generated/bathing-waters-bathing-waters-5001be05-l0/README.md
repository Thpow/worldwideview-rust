# Bathing Waters

WorldWideView Rust data-source package for `arcgis.5001be05a14c.l0`.

ArcGIS FeatureServer layer 'Bathing Waters' from 'Bathing Waters'. This dataset is part of the HeritageMaps.ie Viewer, a web-based spatial data viewer which focuses on the built, cultural and natural heritage around Ireland and offshore. This data may have originated from a third party, please check the description to establish its origin.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5001be05a14c4469a4dc45bbcfbb1c42
- Service: https://services-eu1.arcgis.com/v5dOXTEOb7ZHdNyQ/arcgis/rest/services/Bathing_Waters/FeatureServer
- Layer: `Bathing Waters` (`esriGeometryPoint`)
- Owner: `Heritage_Council_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
