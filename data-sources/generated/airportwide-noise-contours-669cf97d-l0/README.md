# AirportWide — Noise Contours

WorldWideView Rust data-source package for `arcgis.669cf97d7451.l0`.

ArcGIS FeatureServer layer 'Noise Contours' from 'AirportWide'. Service contains airport wide data layers.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=669cf97d74514bd8af8dcb5f5401bbc7
- Service: https://services5.arcgis.com/CYPq8qz3sioNJZoQ/arcgis/rest/services/AirportWide/FeatureServer
- Layer: `Noise Contours` (`esriGeometryPolyline`)
- Owner: `GEOJobe_AEX`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
