# Aircraft Parking Survey

WorldWideView Rust data-source package for `arcgis.c00cc2d8daf7.l0`.

ArcGIS FeatureServer layer 'survey' from 'Aircraft Parking Survey'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c00cc2d8daf74ced8f1c0f69777df4f7
- Service: https://services5.arcgis.com/62o2qANhRqripAuB/arcgis/rest/services/survey123_cb1fd3671fd84fedac3363cc310a3b9e/FeatureServer
- Layer: `survey` (`esriGeometryPoint`)
- Owner: `mbeavers_aviation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
