# OPW Non-Managed

WorldWideView Rust data-source package for `arcgis.8b177ae1b85a.l0`.

ArcGIS FeatureServer layer 'OPW Non-Managed' from 'OPW Non-Managed'. This dataset is part of the HeritageMaps.ie Viewer, a web-based spatial data viewer which focuses on the built, cultural and natural heritage around Ireland and offshore. This data may have originated from a third party, please check the description to establish its origin.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8b177ae1b85a4174b0368ad27f8ef657
- Service: https://services-eu1.arcgis.com/v5dOXTEOb7ZHdNyQ/arcgis/rest/services/OPW_NonManaged/FeatureServer
- Layer: `OPW Non-Managed` (`esriGeometryPoint`)
- Owner: `Heritage_Council_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
