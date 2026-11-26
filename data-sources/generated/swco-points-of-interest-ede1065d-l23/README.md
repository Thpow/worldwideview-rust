# SWCo — Points of Interest

WorldWideView Rust data-source package for `arcgis.ede1065d1242.l23`.

ArcGIS FeatureServer layer 'Points of Interest' from 'SWCo'. SWCo published as feature layer as symbology test

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ede1065d124246f1bea04a9056936c81
- Service: https://services1.arcgis.com/taguadKoI1XFwivx/arcgis/rest/services/SWCO_WebApp_Test2/FeatureServer
- Layer: `Points of Interest` (`esriGeometryPoint`)
- Owner: `analytics_wfrc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
