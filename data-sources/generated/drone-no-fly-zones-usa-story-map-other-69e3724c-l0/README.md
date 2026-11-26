# Drone No Fly Zones USA story map — Other

WorldWideView Rust data-source package for `arcgis.69e3724ceed7.l0`.

ArcGIS FeatureServer layer 'Other' from 'Drone_No_Fly_Zones_USA_story_map'. This layer includes areas in the United States where drones are banned from flying: airports, national parks, state parks, military installations, etc. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=69e3724ceed745ea94126ba16f60f11c
- Service: https://services.arcgis.com/nzS0F0zdNLvs7nc8/arcgis/rest/services/Drone_No_Fly_Zones_USA_story_map/FeatureServer
- Layer: `Other` (`esriGeometryPolygon`)
- Owner: `StoryMaps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
