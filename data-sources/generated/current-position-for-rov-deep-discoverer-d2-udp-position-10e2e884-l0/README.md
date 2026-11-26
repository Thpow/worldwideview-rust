# Current Position for ROV Deep Discoverer — D2 udp position

WorldWideView Rust data-source package for `arcgis.10e2e88486f6.l0`.

ArcGIS FeatureServer layer 'D2_udp_position' from 'Current Position for ROV Deep Discoverer'. This feature layer provides 3D visualization of ROV Deep Discoverer current position for the current NOAA Ship Okeanos Explorer expedition (5 minute update interval). 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=10e2e88486f6495e9a78d5afdcc7f94c
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/current_D2_position/FeatureServer
- Layer: `D2_udp_position` (`esriGeometryPoint`)
- Owner: `ncei_oer_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
