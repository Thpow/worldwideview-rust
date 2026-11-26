# Emergency Management Layers View — Road Blocks

WorldWideView Rust data-source package for `arcgis.f55a4a69bc88.l0`.

ArcGIS FeatureServer layer 'Road Blocks' from 'Emergency_Management_Layers_View'. This is information that Emergency Management can provide during an incident such as wildfire.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f55a4a69bc884c06a345ef4d8c2c4043
- Service: https://services6.arcgis.com/kL9uP9rflLEjUDsy/arcgis/rest/services/Emergency_Management_Layers_View/FeatureServer
- Layer: `Road Blocks` (`esriGeometryPoint`)
- Owner: `pw_lorib`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
