# AQ Sites (Public) — Sensor Data and AQI

WorldWideView Rust data-source package for `arcgis.f0df92971905.l0`.

ArcGIS FeatureServer layer 'Sensor Data and AQI' from 'AQ Sites (Public)'. Air quality monitoring locations around the state, along with air quality index values for PM25 and PM10.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f0df929719054aadb34a514bc88110ef
- Service: https://services.arcgis.com/8MMg7skvEbOESlSM/arcgis/rest/services/AQ_Sites_Public/FeatureServer
- Layer: `Sensor Data and AQI` (`esriGeometryPoint`)
- Owner: `adecadmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
