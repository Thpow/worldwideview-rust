# EV Charging Stations

WorldWideView Rust data-source package for `arcgis.cbfa63ff4414.l0`.

ArcGIS FeatureServer layer 'Charging_Stations' from 'EV Charging Stations'. Electric Vehicle Charging Stations

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cbfa63ff44144739885d125fc38063ea
- Service: https://services.arcgis.com/pA2nEVnB6tquxgOW/arcgis/rest/services/EV_Charging_Stations/FeatureServer
- Layer: `Charging_Stations` (`esriGeometryPoint`)
- Owner: `cmeredith@utah.gov_uplan`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
