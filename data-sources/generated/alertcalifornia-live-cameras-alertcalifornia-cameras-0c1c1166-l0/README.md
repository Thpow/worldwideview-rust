# ALERT California Live Cameras — ALERT California Cameras

WorldWideView Rust data-source package for `arcgis.0c1c1166688f.l0`.

ArcGIS FeatureServer layer 'ALERTCalifornia Cameras' from 'ALERTCalifornia Live Cameras'. A live data feed from the ALERTCalifornia | UC San Diego camera network deployed throughout California to prepare, respond, and recover from natural disasters.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0c1c1166688f4f2db938194799337be4
- Service: https://services8.arcgis.com/X84q166Srnyl4JMV/arcgis/rest/services/ALERTCalifornia_Camera_Feed/FeatureServer
- Layer: `ALERTCalifornia Cameras` (`esriGeometryPoint`)
- Owner: `ALERTCaliforniaProcess`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
