# UVic EVCharging FM — uvic ev charging stations

WorldWideView Rust data-source package for `arcgis.51619bf71e64.l0`.

ArcGIS FeatureServer layer 'uvic_ev_charging_stations' from 'UVic_EVCharging_FM'. Point layer of EV charging locations around UVic Campus 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=51619bf71e644498b5b35fef5c982b44
- Service: https://services2.arcgis.com/qRqOFxxnwUHOSocZ/arcgis/rest/services/uvic_ev_charging_feb/FeatureServer
- Layer: `uvic_ev_charging_stations` (`esriGeometryPoint`)
- Owner: `F_Management_6`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
