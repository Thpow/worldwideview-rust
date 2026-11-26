# Drone Flights Public View — Drone Flight

WorldWideView Rust data-source package for `arcgis.2ef050d9fba4.l0`.

ArcGIS FeatureServer layer 'Drone_Flight' from 'Drone_Flights_Public_View'. This layer is contains all the drone flights conducted by the Douglas County GIS Department.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2ef050d9fba446478213fc527d804a99
- Service: https://services.arcgis.com/pDAi2YK0L0QxVJHj/arcgis/rest/services/Drone_Flights_Public_View/FeatureServer
- Layer: `Drone_Flight` (`esriGeometryPoint`)
- Owner: `festrada-ayala`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
