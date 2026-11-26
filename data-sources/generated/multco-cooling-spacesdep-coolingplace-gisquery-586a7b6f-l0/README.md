# MultCo Cooling SpacesDEP — Cooling Place GISquery

WorldWideView Rust data-source package for `arcgis.586a7b6f188d.l0`.

ArcGIS FeatureServer layer 'CoolingPlace_GISquery' from 'MultCo_Cooling_SpacesDEP'. The data connection for this layer is broken and a new on is in process to be completed by 07/03/2024 - note the name on this layer is now DEP (for deprecated).Comprehensive dataset of severe weather support centers such as cooling areas for heat events (pools, misters, AC facilities, etc.) or warming centers in winter.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=586a7b6f188d4bf5ae77045202896d74
- Service: https://services5.arcgis.com/x7DNZL1YqNQVNykA/arcgis/rest/services/Weather_event_support_centers_worksheet_for_Multnomah_County/FeatureServer
- Layer: `CoolingPlace_GISquery` (`esriGeometryPoint`)
- Owner: `waynec@co.multnomah.or.us_multco`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
