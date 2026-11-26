# Global Weather and Oceanographic Stations Data — Stations

WorldWideView Rust data-source package for `arcgis.b311b2b94398.l0`.

ArcGIS FeatureServer layer 'Stations' from 'Global Weather and Oceanographic Stations Data'. This Feature Service provides global meteorological and oceanographic observations from weather stations and buoys, essential for weather forecasting, aviation, and marine navigation.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b311b2b9439842bc97bc2b5a998bbfc0
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/ArcGIS/rest/services/NOAA_METAR_current_wind_speed_direction_v1/FeatureServer
- Layer: `Stations` (`esriGeometryPoint`)
- Owner: `cmccullough_BentEar`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
