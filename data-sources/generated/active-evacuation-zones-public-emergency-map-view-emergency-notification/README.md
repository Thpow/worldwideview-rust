# Active Evacuation Zones - Public Emergency Map view — Emergency Notification Areas

WorldWideView Rust data-source package for `arcgis.bfaa20e99c99.l0`.

ArcGIS FeatureServer layer 'Emergency Notification Areas' from 'Active Evacuation Zones - Public Emergency Map view'. This feature service contains real-world emergency public information. This is a live service that contains near real-time evacuation areas and other critical emergency notifications. Data is pulled directly from Genasys EVAC, a evacuation management tool with regional adoption. Data refresh from Genasys EVAC to the ArcGIS Online live feed may take

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bfaa20e99c99439b899c28968efd71b3
- Service: https://services1.arcgis.com/1vIhDJwtG5eNmiqX/arcgis/rest/services/Emergency_Notification_Areas_view/FeatureServer
- Layer: `Emergency Notification Areas` (`esriGeometryPolygon`)
- Owner: `OES_Dev`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
