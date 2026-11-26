# US Wildfire Activity — Alpine County

WorldWideView Rust data-source package for `arcgis.6d5e4579d156.l0`.

ArcGIS FeatureServer layer 'AlpineCounty' from 'US Wildfire Activity Web Map_WFL1'. This is a map of US wildfire locations (active/recent) and other sources of information related to wildfires.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6d5e4579d1564b5c938f21dffc68b891
- Service: https://services1.arcgis.com/9z9tEfqo0TExR9C8/arcgis/rest/services/US_Wildfire_Activity_Web_Map_WFL1/FeatureServer
- Layer: `AlpineCounty` (`esriGeometryPolyline`)
- Owner: `GIS_AlpineCo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
