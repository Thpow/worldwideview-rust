# Drone exclusion areas near Ontario Airports and Helipads — heliports

WorldWideView Rust data-source package for `arcgis.77ff95fc2eb2.l1`.

ArcGIS FeatureServer layer 'heliports' from 'Drone exclusion areas near Ontario Airports and Helipads_WFL1'. If you are considering using a drone service for an event, you'll need to determine how close your event is to any nearby airports and helipads. Transport Canada restricts drones from flying near these areas. The distances are: 5.6 kilometres (3 nautical miles) from airports 1.9 kilometres (1 nautical mile) from heliports If you are near a boundary

- ArcGIS item: https://www.arcgis.com/home/item.html?id=77ff95fc2eb24fd9851f823baa9900ee
- Service: https://services7.arcgis.com/AHJOWTX3sFcnmA9U/arcgis/rest/services/Drone_exclusion_areas_near_Ontario_Airports_and_Helipads_WFL1/FeatureServer
- Layer: `heliports` (`esriGeometryPoint`)
- Owner: `Motemp`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
