# BLE Floodplain Data of Grand, Emery, and Carbon Counties — Stream Gauges

WorldWideView Rust data-source package for `arcgis.f815364e24b4.l4`.

ArcGIS FeatureServer layer 'Stream Gauges' from 'BLE Floodplain Data of Grand, Emery, and Carbon Counties'. Base Level Engineering floodplain and reference layer datasets for the Grand, Emery, and Carbon Counties.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f815364e24b446b4bedb775a28ab6b53
- Service: https://services5.arcgis.com/OCY4MgI6bGqUzBPm/arcgis/rest/services/Grand_Emory_Carbon_Discovery_Map_WFL/FeatureServer
- Layer: `Stream Gauges` (`esriGeometryPoint`)
- Owner: `Austin.Beck@aecom.com_aecom`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
