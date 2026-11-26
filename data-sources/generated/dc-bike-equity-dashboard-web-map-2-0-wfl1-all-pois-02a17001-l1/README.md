# DC Bike Equity Dashboard 2 0 — ALL Pois

WorldWideView Rust data-source package for `arcgis.02a170010fc3.l1`.

ArcGIS FeatureServer layer 'ALL_POIs' from 'DC Bike Equity Dashboard _ Web Map 2_0_WFL1'. DC Bike Equity Dashboard - Web Map 2.0 with changes to metric weights and removal of many off-street bike trails (mountain bike).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=02a170010fc34f97a8b2c874af7c3897
- Service: https://services.arcgis.com/nzS0F0zdNLvs7nc8/arcgis/rest/services/DC_Bike_Equity_Dashboard___Web_Map_2_0_WFL1/FeatureServer
- Layer: `ALL_POIs` (`esriGeometryPoint`)
- Owner: `craig_storymaps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
