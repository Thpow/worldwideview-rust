# TU Campus Map Parking — EV Charging Stations

WorldWideView Rust data-source package for `arcgis.90dce23adca9.l500`.

ArcGIS FeatureServer layer 'EV Charging Stations' from 'TU Campus Map Parking'. Parking data for campus. Data in use by new campus map.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=90dce23adca9446ea0b555f77a74d74f
- Service: https://services1.arcgis.com/ZwA0Q1mheCEc5yXS/arcgis/rest/services/TU_Campus_Map_Parking/FeatureServer
- Layer: `EV Charging Stations` (`esriGeometryPoint`)
- Owner: `campusmap_serviceaccount`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
