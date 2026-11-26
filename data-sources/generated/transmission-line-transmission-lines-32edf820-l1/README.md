# Transmission Line — Transmission Lines

WorldWideView Rust data-source package for `arcgis.32edf82038fd.l1`.

ArcGIS FeatureServer layer 'Transmission Lines' from 'Transmission Line'. Transmission lines under Oregon Energy Facility Siting Council jurisdiction. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=32edf82038fd4319b867c148f25da7fd
- Service: https://services.arcgis.com/uUvqNMGPm7axC2dD/arcgis/rest/services/Transmission_Line/FeatureServer
- Layer: `Transmission Lines` (`esriGeometryPolygon`)
- Owner: `jim.gores_odoe`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
