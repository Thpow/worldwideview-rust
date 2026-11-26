# Hazard - Weather - Live - Point - Weather Stations / Wind, Temp, RH (NOAA/Esri) — Stations

WorldWideView Rust data-source package for `arcgis.8706eec4b452.l0`.

ArcGIS FeatureServer layer 'Stations' from 'Hazard - Weather - Live - Point - Weather Stations / Wind, Temp, RH (NOAA/Esri)'. The Current Weather and Wind Station Data layer is created from hourly METAR station data provided from NOAA and contains approximately 11 weather variables for each location.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8706eec4b4524e7292a0c77a5f392271
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/NOAA_METAR_current_wind_speed_direction_v1/FeatureServer
- Layer: `Stations` (`esriGeometryPoint`)
- Owner: `FEMA_Region9_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
