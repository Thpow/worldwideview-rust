# NOAA METAR current wind speed direction - Buoys — Stations

WorldWideView Rust data-source package for `arcgis.7d4705bd5fbd.l0`.

ArcGIS FeatureServer layer 'Stations' from 'NOAA_METAR_current_wind_speed_direction_v1 - Buoys'. National Data Buoy Center (NDBC) observations of atmospheric and oceanographic variables, with marine hazard categories highlighted.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7d4705bd5fbd4ba79a038028894851b3
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/NOAA_METAR_current_wind_speed_direction_v1/FeatureServer
- Layer: `Stations` (`esriGeometryPoint`)
- Owner: `NWS.CRP_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
