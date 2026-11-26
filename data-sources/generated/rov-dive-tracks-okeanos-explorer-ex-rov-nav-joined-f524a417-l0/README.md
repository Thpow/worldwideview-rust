# ROV Dive Tracks - Okeanos Explorer — EX rov nav joined

WorldWideView Rust data-source package for `arcgis.f524a41748af.l0`.

ArcGIS FeatureServer layer 'EX_rov_nav_joined' from 'ROV Dive Tracks - Okeanos Explorer '. This feature layer provides 2D and 3D visualizations of dive tracks as observed by remotely operated vehicle (ROV) Deep Discoverer operated by NOAA Ship Okeanos Explorer (2013-present).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f524a41748af480abb6844b084a2c649
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/EX_rov_nav_gdb/FeatureServer
- Layer: `EX_rov_nav_joined` (`esriGeometryPolyline`)
- Owner: `ncei_oer_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
