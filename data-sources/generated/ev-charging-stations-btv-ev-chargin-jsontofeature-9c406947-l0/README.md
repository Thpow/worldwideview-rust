# EV Charging Stations — BTV EV Chargin JSON To Feature

WorldWideView Rust data-source package for `arcgis.9c40694727cf.l0`.

ArcGIS FeatureServer layer 'BTV_EV_Chargin_JSONToFeature' from 'EV Charging Stations'. EV charging stations in Burlington. This data is created and maintained by the US Department of Energy Alternative Fuels Data Center. Credits: US Dept of Energy. Link: https://afdc.energy.gov/stations/#/find/nearest?fuel=ELEC

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9c40694727cf4df899fa5ce5972a2c92
- Service: https://services1.arcgis.com/1bO0c7PxQdsGidPK/arcgis/rest/services/EV_Charging_Stations/FeatureServer
- Layer: `BTV_EV_Chargin_JSONToFeature` (`esriGeometryPoint`)
- Owner: `wrich@burlingtonvt.gov`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
