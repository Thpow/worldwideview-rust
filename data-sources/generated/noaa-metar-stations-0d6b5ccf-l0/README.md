# NOAA METAR — Stations

WorldWideView Rust data-source package for `arcgis.0d6b5ccf7138.l0`.

ArcGIS FeatureServer layer 'Stations' from 'NOAA METAR'. The Current Weather Conditions layer is created from hourly METAR and buoy data provided from NOAA. A typical METeorological Aerodrome Report (METAR), also known as an aviation routine weather report, contains several weather variables for each land-based station location, including: temperature dew point wind speed gust and direction precipitation

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0d6b5ccf713840b98ba1b675b084a643
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/NOAA_METAR_current_wind_speed_direction_v1/FeatureServer
- Layer: `Stations` (`esriGeometryPoint`)
- Owner: `CarmelWastewater`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
