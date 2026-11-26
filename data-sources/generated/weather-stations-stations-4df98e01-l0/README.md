# Weather Stations

WorldWideView Rust data-source package for `arcgis.4df98e0119dc.l0`.

ArcGIS FeatureServer layer 'Stations' from 'Weather Stations'. The Current Weather and Wind Station Data layer is created from hourly METAR station data provided from NOAA and contains approximately 11 weather variables for each location.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4df98e0119dc4557914b3c30d7657b0a
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/NOAA_METAR_current_wind_speed_direction_v1/FeatureServer
- Layer: `Stations` (`esriGeometryPoint`)
- Owner: `bmcclenathan`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
