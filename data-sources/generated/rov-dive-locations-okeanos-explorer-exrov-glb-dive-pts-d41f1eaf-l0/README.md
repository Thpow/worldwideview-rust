# ROV Dive Locations - Okeanos Explorer — EXrov glb dive pts

WorldWideView Rust data-source package for `arcgis.d41f1eaf0c0c.l0`.

ArcGIS FeatureServer layer 'EXrov_glb_dive_pts' from 'ROV Dive Locations - Okeanos Explorer '. This feature layer provides the locations of remotely operated vehicle (ROV) dive sites operated by NOAA Ship Okeanos Explorer, including dives from ROV Little Hercules (2010-2013) and ROV Deep Discoverer (2013-current). 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d41f1eaf0c0c4e258d63eb05ee91d1f5
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/EX_ROV_Dive_Pts/FeatureServer
- Layer: `EXrov_glb_dive_pts` (`esriGeometryPoint`)
- Owner: `ncei_oer_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
