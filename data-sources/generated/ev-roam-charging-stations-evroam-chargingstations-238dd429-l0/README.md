# EV Roam charging stations

WorldWideView Rust data-source package for `arcgis.238dd4298c04.l0`.

ArcGIS FeatureServer layer 'EVRoam_ChargingStations' from 'EV Roam charging stations'. EV (electric vehicle) Roam data provides the locations of public charging stations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=238dd4298c0445d8ac8567eefe22413e
- Service: https://services.arcgis.com/CXBb7LAjgIIdcsPt/arcgis/rest/services/EV_Roam_charging_stations/FeatureServer
- Layer: `EVRoam_ChargingStations` (`esriGeometryPoint`)
- Owner: `Open.Data_NZTA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
