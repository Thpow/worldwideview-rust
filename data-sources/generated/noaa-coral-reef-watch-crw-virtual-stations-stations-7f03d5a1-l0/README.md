# NOAA Coral Reef Watch (CRW) Virtual Stations (CA Office of Emergency Services GIS)

WorldWideView Rust data-source package for `arcgis.7f03d5a184ba.l0`.

ArcGIS FeatureServer layer 'Stations' from 'NOAA Coral Reef Watch (CRW) Virtual Stations'. Current bleaching conditions around the world using data from NOAA's Coral Reef Watch program. Data updates daily.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7f03d5a184ba419593cc9dbad1181d28
- Service: https://services9.arcgis.com/RHVPKKiFTONKtxq3/arcgis/rest/services/Coral_Reef_Stations/FeatureServer
- Layer: `Stations` (`esriGeometryPoint`)
- Owner: `CA_Office_of_Emergency_Services_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
