# WS Weather Stations

WorldWideView Rust data-source package for `arcgis.905a42ed4829.l0`.

ArcGIS FeatureServer layer 'WS_Weather_Stations' from 'WS_Weather_Stations'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=905a42ed48294477849727b020b4b487
- Service: https://services2.arcgis.com/Z7dKbKOS6FYviFuX/arcgis/rest/services/WS_Weather_Stations/FeatureServer
- Layer: `WS_Weather_Stations` (`esriGeometryPoint`)
- Owner: `SA_BI_GIS_AFSC1`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
