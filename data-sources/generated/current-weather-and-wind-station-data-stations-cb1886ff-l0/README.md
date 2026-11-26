# Current Weather and Wind Station Data — Stations

WorldWideView Rust data-source package for `arcgis.cb1886ff0a9d.l0`.

ArcGIS FeatureServer layer 'Stations' from 'Current Weather and Wind Station Data'. The Current Weather and Wind Station Data layer is created from hourly METAR station data provided from NOAA and contains approximately 11 weather variables for each location around the globe.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cb1886ff0a9d4156ba4d2fadd7e8a139
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/NOAA_METAR_current_wind_speed_direction_v1/FeatureServer
- Layer: `Stations` (`esriGeometryPoint`)
- Owner: `esri_livefeeds2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
