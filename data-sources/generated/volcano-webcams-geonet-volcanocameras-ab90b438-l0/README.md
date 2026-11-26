# Volcano Webcams (Geonet) — Volcano Cameras

WorldWideView Rust data-source package for `arcgis.ab90b438e6dc.l0`.

ArcGIS FeatureServer layer 'VolcanoCameras' from 'Volcano Webcams (Geonet)'. Live Volcano Webcams from GeoNet. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ab90b438e6dc4caf8dcd334b6973c639
- Service: https://services.arcgis.com/XTtANUDT8Va4DLwI/arcgis/rest/services/VolcanoWebCamTest/FeatureServer
- Layer: `VolcanoCameras` (`esriGeometryPoint`)
- Owner: `eaglegis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
