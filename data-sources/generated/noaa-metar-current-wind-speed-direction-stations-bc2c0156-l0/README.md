# NOAA METAR Current Wind Speed Direction — Stations

WorldWideView Rust data-source package for `arcgis.bc2c01564086.l0`.

ArcGIS FeatureServer layer 'Stations' from 'NOAA METAR Current Wind Speed Direction'. A typical METAR contains data for the temperature, dew point, wind speed and direction, precipitation, cloud cover and heights, visibility, and barometric pressure. A METAR may also contain information on precipitation amounts, lightning, and other i

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bc2c015640864e83bb1c43f26184a39e
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/ArcGIS/rest/services/NOAA_METAR_current_wind_speed_direction_v1/FeatureServer
- Layer: `Stations` (`esriGeometryPoint`)
- Owner: `eherna60_uagis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
