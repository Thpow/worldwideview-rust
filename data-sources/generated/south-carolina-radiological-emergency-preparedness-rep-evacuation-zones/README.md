# South Carolina Radiological Emergency Preparedness (REP) Evacuation Zones

WorldWideView Rust data-source package for `arcgis.bb9a657dd6f1.l0`.

ArcGIS FeatureServer layer 'REP_Evacuation_Zones' from 'South Carolina Radiological Emergency Preparedness (REP) Evacuation Zones'. South Carolna Radiological Emergency Preparedness Evacuation Zones. Evacuation zones are shown for each of the respective nuclear facilities that may impact South Carolina. Evacuation zones rarely change. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bb9a657dd6f1455c863c0d1116ae8bff
- Service: https://services1.arcgis.com/TXIoeSnCA2m7KVZj/arcgis/rest/services/SC_REP_EVAC_ZONE/FeatureServer
- Layer: `REP_Evacuation_Zones` (`esriGeometryPolygon`)
- Owner: `GISManager_scemd`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
