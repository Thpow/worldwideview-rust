# ET-IDWR Stations

WorldWideView Rust data-source package for `arcgis.4cea92b7c561.l0`.

ArcGIS FeatureServer layer 'EtIdwrStations' from 'ET-IDWR Stations'. This dataset reflects weather station locations in and surrounding the state of Idaho that are available on the ET-IDWR website (https://et-idwr.idaho.gov/). The data set can be used to find the ET-IDWR station nearest a location of interest.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4cea92b7c5614ab4a5c252dfca060d65
- Service: https://gis.idwr.idaho.gov/hosting/rest/services/ScientificRasters/EtIdwrStations/FeatureServer
- Layer: `EtIdwrStations` (`esriGeometryPoint`)
- Owner: `IdahoDeptWaterResources`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
