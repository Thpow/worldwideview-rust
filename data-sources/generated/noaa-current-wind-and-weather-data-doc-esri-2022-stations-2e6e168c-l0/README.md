# NOAA Current Wind and Weather Data (DOC & Esri 2022) — Stations

WorldWideView Rust data-source package for `arcgis.2e6e168ca335.l0`.

ArcGIS FeatureServer layer 'Stations' from 'NOAA Current Wind and Weather Data (DOC & Esri 2022)'. This EPA content item depicts wind and weather data updated hourly by NOAA from METAR stations worldwide. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2e6e168ca3354901b44db8d00018f81f
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/NOAA_METAR_current_wind_speed_direction_v1/FeatureServer
- Layer: `Stations` (`esriGeometryPoint`)
- Owner: `EPA_GEO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
