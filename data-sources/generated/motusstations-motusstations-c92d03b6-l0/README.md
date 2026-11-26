# Motus Stations

WorldWideView Rust data-source package for `arcgis.c92d03b6e640.l0`.

ArcGIS FeatureServer layer 'MotusStations' from 'MotusStations'. Motus Stations! Data downloaded from Motus.org Motus Data Download Portal - - "Receiver deployments" excel spreadsheet. Data was filtered to obtain NERRS stations with the attributes: motusRecvID, recvProjectID, deploymentStatus, siteName, dtStart, latitude, and longitude. - - Cape Fear Bird Observatory

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c92d03b6e640411aa959ab1823c641ea
- Service: https://services2.arcgis.com/kCu40SDxsCGcuUWO/arcgis/rest/services/MotusStations/FeatureServer
- Layer: `MotusStations` (`esriGeometryPoint`)
- Owner: `elizabeth.pinnix_ncdenr`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
