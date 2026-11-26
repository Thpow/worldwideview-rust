# Bus and Railway Stations (View) — Bus and rail stations OSM

WorldWideView Rust data-source package for `arcgis.bcd679de1627.l0`.

ArcGIS FeatureServer layer 'Bus_and_rail_stations_OSM' from 'Bus and Railway Stations (View)'. Bus and railway stations included in The University of Edinburgh Campus Map: https://www.ed.ac.uk/maps/maps

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bcd679de16274c15a212c30b6b0e4a6d
- Service: https://services-eu1.arcgis.com/wdkaMMi37JKIwKkl/arcgis/rest/services/Stations_Bus_Railway_View/FeatureServer
- Layer: `Bus_and_rail_stations_OSM` (`esriGeometryPoint`)
- Owner: `edinburgh.campusmap_edinageo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
