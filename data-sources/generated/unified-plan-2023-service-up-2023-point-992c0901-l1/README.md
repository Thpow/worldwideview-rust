# Unified Plan 2023 Service — UP 2023 Point

WorldWideView Rust data-source package for `arcgis.992c09014ac1.l1`.

ArcGIS FeatureServer layer 'UP_2023_Point' from 'Unified Plan 2023 Service'. This service contains highway, transit, and active transportation projects from MPO Regional Transportation Plans (RTP) and the UDOT rural Long Range Plan (LRP) for 2023. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=992c09014ac1447689a75afefdea5ee8
- Service: https://services.arcgis.com/pA2nEVnB6tquxgOW/arcgis/rest/services/UP_2023_Service/FeatureServer
- Layer: `UP_2023_Point` (`esriGeometryPoint`)
- Owner: `gbusch@bio-west.com_uplan`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
