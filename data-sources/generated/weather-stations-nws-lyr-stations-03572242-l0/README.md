# Weather Stations NWS Lyr — Stations

WorldWideView Rust data-source package for `arcgis.03572242c7ed.l0`.

ArcGIS FeatureServer layer 'Stations' from 'Weather_Stations_NWS_Lyr'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=03572242c7ed453f9345354a4e23e0fd
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/NOAA_METAR_current_wind_speed_direction_v1/FeatureServer
- Layer: `Stations` (`esriGeometryPoint`)
- Owner: `ag.tf1`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
