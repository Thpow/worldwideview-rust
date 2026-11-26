# EV Charging Stations (robevans@HNTB.com HNTBCorp)

WorldWideView Rust data-source package for `arcgis.2b89ccb980fb.l1`.

ArcGIS FeatureServer layer 'EV Charging Stations' from 'EV Charging Stations'. Existing EV Chargers as downloaded on 6/9/22 from https://afdc.energy.gov/data_download and filtered to show only fuel_type_code ='ELEC'

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2b89ccb980fb4b5fb18d82f3819adada
- Service: https://services.arcgis.com/rD2ylXRs80UroD90/arcgis/rest/services/EV_Charging_Stations/FeatureServer
- Layer: `EV Charging Stations` (`esriGeometryPoint`)
- Owner: `robevans@HNTB.com_HNTBCorp`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
