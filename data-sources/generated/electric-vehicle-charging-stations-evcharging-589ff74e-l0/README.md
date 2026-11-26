# Electric Vehicle Charging Stations — EVCharging

WorldWideView Rust data-source package for `arcgis.589ff74e3711.l0`.

ArcGIS FeatureServer layer 'EVCharging' from 'Electric Vehicle Charging Stations'. Publicly-accessible Electric Vehicle (EV) charging locations located in Bloomington, IN. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=589ff74e3711433d878853e4c2dd9755
- Service: https://services9.arcgis.com/47GwVXZ9a8thrviM/arcgis/rest/services/PublicData_EVCharging/FeatureServer
- Layer: `EVCharging` (`esriGeometryPoint`)
- Owner: `cob-gis_bloomingtonin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
