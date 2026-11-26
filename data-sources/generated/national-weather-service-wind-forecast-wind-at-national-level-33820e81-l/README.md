# National Weather Service Wind Forecast — Wind at National Level

WorldWideView Rust data-source package for `arcgis.33820e818ebc.l0`.

ArcGIS FeatureServer layer 'Wind at National Level' from 'National Weather Service Wind Forecast'. Wind forecast for the next 72 hours across the Continental United States.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=33820e818ebc4661b01bcd47e5f2a57e
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/NDFD_WindForecast_v1/FeatureServer
- Layer: `Wind at National Level` (`esriGeometryMultipoint`)
- Owner: `esri_livefeeds2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
