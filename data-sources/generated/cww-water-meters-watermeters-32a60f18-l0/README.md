# CWW Water Meters

WorldWideView Rust data-source package for `arcgis.32a60f186edd.l0`.

ArcGIS FeatureServer layer 'WaterMeters' from 'CWW_Water_Meters'. Water Meters

- ArcGIS item: https://www.arcgis.com/home/item.html?id=32a60f186edd4cb8adc970849ca5066a
- Service: https://services9.arcgis.com/Uu1wlLJm6JsjupGL/arcgis/rest/services/CWW_Water_Meters/FeatureServer
- Layer: `WaterMeters` (`esriGeometryPoint`)
- Owner: `CabotWaterworks`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
