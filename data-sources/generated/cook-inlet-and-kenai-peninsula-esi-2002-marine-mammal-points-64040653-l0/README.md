# Cook Inlet and Kenai Peninsula ESI 2002 — marine mammal points

WorldWideView Rust data-source package for `arcgis.64040653d537.l0`.

ArcGIS FeatureServer layer 'marine mammal points' from 'Cook Inlet and Kenai Peninsula ESI 2002'. Environmental Sensitivity Index (ESI) data characterize the marine and coastal environments and wildlife based on sensitivity to spilled oil.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=64040653d5374841ac6fd3fe3259ce70
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/Cook_Inlet_Alaska_ESI_2002/FeatureServer
- Layer: `marine mammal points` (`esriGeometryPoint`)
- Owner: `zachary.whelan_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
