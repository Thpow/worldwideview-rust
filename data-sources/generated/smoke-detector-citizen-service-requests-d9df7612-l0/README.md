# Smoke Detector — Citizen Service Requests

WorldWideView Rust data-source package for `arcgis.d9df76126e49.l0`.

ArcGIS FeatureServer layer 'Citizen Service Requests' from 'Smoke Detector'. General service request hosted service from AGOL Template for AMS (City Works) use of Crowd Source Reporter App.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d9df76126e4941768abb448b27d98361
- Service: https://services.arcgis.com/qDOnMQ2aoGtLgVxL/arcgis/rest/services/Smoke_Detector/FeatureServer
- Layer: `Citizen Service Requests` (`esriGeometryPoint`)
- Owner: `CWPflugerville`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
