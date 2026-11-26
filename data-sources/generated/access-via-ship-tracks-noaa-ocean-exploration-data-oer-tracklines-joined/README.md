# Access via Ship Tracks - NOAA Ocean Exploration Data — OER tracklines joined

WorldWideView Rust data-source package for `arcgis.d3df253ca2d8.l0`.

ArcGIS FeatureServer layer 'OER_tracklines_joined' from 'Access via Ship Tracks - NOAA Ocean Exploration Data'. This feature layer provides data access to NOAA Ocean Exploration collections with valid ship navigation information (2001-present). This layer includes NOAA Ship Okeanos Explorer expeditions. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d3df253ca2d847bb8dc829e5148b4357
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/OER_Cruise_Tracklines/FeatureServer
- Layer: `OER_tracklines_joined` (`esriGeometryPolyline`)
- Owner: `ncei_oer_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
