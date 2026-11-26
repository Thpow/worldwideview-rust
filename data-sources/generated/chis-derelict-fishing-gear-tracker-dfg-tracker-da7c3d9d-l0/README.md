# CHIS Derelict Fishing Gear Tracker — DFG Tracker

WorldWideView Rust data-source package for `arcgis.da7c3d9d4752.l0`.

ArcGIS FeatureServer layer 'DFG Tracker' from 'CHIS Derelict Fishing Gear Tracker'. Santa Rosa Island Research Station (SRIRS) derelict fishing gear tracker. Data collected on and around the beaches of the Channel Islands National Park and Sanctuary. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=da7c3d9d4752443f996bd7e5ad2887d5
- Service: https://services5.arcgis.com/FDIcdEEqy1cBDX8N/arcgis/rest/services/Left_Behind_Debris/FeatureServer
- Layer: `DFG Tracker` (`esriGeometryPoint`)
- Owner: `SRI_CSUCIGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
