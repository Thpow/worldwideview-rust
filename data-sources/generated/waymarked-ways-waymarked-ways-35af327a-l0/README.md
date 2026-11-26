# Waymarked Ways

WorldWideView Rust data-source package for `arcgis.35af327a66e4.l0`.

ArcGIS FeatureServer layer 'Waymarked Ways' from 'Waymarked Ways'. This dataset is part of the HeritageMaps.ie Viewer, a web-based spatial data viewer which focuses on the built, cultural and natural heritage around Ireland and offshore. This data may have originated from a third party, please check the description to establish its origin.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=35af327a66e44e87a9a58179fc16efdc
- Service: https://services-eu1.arcgis.com/v5dOXTEOb7ZHdNyQ/arcgis/rest/services/Waymarked_Ways/FeatureServer
- Layer: `Waymarked Ways` (`esriGeometryPolyline`)
- Owner: `Heritage_Council_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
