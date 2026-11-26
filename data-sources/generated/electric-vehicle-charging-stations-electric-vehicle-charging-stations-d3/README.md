# Electric Vehicle Charging Stations (Open Hamilton)

WorldWideView Rust data-source package for `arcgis.d36bd2c10363.l2`.

ArcGIS FeatureServer layer 'Electric Vehicle Charging Stations' from 'Electric Vehicle Charging Stations'. Locations of EV charging stations in Hamilton.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d36bd2c10363488aba5131db29c9cc2a
- Service: https://services.arcgis.com/rYz782eMbySr2srL/arcgis/rest/services/Electric_Vehicle_Charging_Stations/FeatureServer
- Layer: `Electric Vehicle Charging Stations` (`esriGeometryPoint`)
- Owner: `OpenHamilton`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
