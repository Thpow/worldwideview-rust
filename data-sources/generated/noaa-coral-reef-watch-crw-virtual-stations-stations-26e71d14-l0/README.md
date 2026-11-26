# NOAA Coral Reef Watch (CRW) Virtual Stations: Stations

WorldWideView Rust data-source package for `arcgis.26e71d14067c.l0`.

ArcGIS FeatureServer layer 'Stations' from 'NOAA Coral Reef Watch (CRW) Virtual Stations'. Current bleaching conditions around the world using data from NOAA's Coral Reef Watch program. Data updates daily.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=26e71d14067c4b3f8dd31d1a4e008cfb
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/Coral_Reef_Stations/FeatureServer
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
