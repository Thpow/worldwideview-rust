# DCR Electric Vehicle Charging Stations (Layer View) — EV DCR Chargingstation

WorldWideView Rust data-source package for `arcgis.b625843308ed.l0`.

ArcGIS FeatureServer layer 'EV_DCR_CHARGINGSTATION' from 'DCR Electric Vehicle Charging Stations (Layer View)'. Massachusettes DCR electric vehicle charging stations.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b625843308ed4e3e8e016bf870d1ab80
- Service: https://services1.arcgis.com/7iJyYTjCtKsZS1LR/arcgis/rest/services/EV_Charging_Stations_Public_View/FeatureServer
- Layer: `EV_DCR_CHARGINGSTATION` (`esriGeometryPoint`)
- Owner: `DCRStateParks`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
