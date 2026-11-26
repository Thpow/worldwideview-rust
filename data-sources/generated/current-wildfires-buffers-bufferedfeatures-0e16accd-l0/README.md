# Current Wildfires Buffers — Buffered Features

WorldWideView Rust data-source package for `arcgis.0e16accd2c19.l0`.

ArcGIS FeatureServer layer 'BufferedFeatures' from 'Current Wildfires Buffers'. Buffered wildfire incident features with incident details, acreage calculations, and buffer distance information for parts of western Colorado.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0e16accd2c1949a6b2df37c793ff68a7
- Service: https://services6.arcgis.com/KaHXE9OkiB9e63uE/arcgis/rest/services/cw_buffer_fl5/FeatureServer
- Layer: `BufferedFeatures` (`esriGeometryPolygon`)
- Owner: `GIS@UtahDEM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
