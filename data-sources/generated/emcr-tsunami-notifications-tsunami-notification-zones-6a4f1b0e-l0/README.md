# EMCR Tsunami Notifications — Tsunami Notification Zones

WorldWideView Rust data-source package for `arcgis.6a4f1b0ed65f.l0`.

ArcGIS FeatureServer layer 'Tsunami_Notification_Zones' from 'EMCR Tsunami Notifications'. The Emergency Management and Climate Readiness British Columbia (EMCR) Tsunami Notifications are updated by EmergencyInfoBC and serve as a reference for current public safety tsunami conditions for British Columbia.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6a4f1b0ed65f400a96e2360680a927be
- Service: https://services6.arcgis.com/ubm4tcTYICKBpist/arcgis/rest/services/EMBC_Tsunami_Notifications_VIEW/FeatureServer
- Layer: `Tsunami_Notification_Zones` (`esriGeometryPolygon`)
- Owner: `EM.EMBC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
