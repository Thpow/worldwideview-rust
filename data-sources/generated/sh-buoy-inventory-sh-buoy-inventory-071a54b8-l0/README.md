# sh Buoy inventory

WorldWideView Rust data-source package for `arcgis.071a54b8bd68.l0`.

ArcGIS FeatureServer layer 'sh_Buoy_inventory' from 'sh_Buoy_inventory'. Harbor buoy inventory records for Bainbridge Island, Washington, with location and permit details.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=071a54b8bd684fcfa21e3ae8cf8f4bf8
- Service: https://services5.arcgis.com/0Q6HuHqqcg7Zo8zH/arcgis/rest/services/sh_Buoy_inventory/FeatureServer
- Layer: `sh_Buoy_inventory` (`esriGeometryPoint`)
- Owner: `cobiuser1`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
