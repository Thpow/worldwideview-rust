# Valley Metro Park and Rides: ParkAndRides

WorldWideView Rust data-source package for `arcgis.53d73b69fc59.l0`.

ArcGIS FeatureServer layer 'ParkAndRides' from 'Valley Metro Park and Rides'. Valley Metro Park-and-Ride locations. Facilities are provided for parking vehicles while using transit services, either bus or light rail. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=53d73b69fc5940fcacd74020b078dc19
- Service: https://services2.arcgis.com/2t1927381mhTgWNC/arcgis/rest/services/ParkAndRides/FeatureServer
- Layer: `ParkAndRides` (`esriGeometryPoint`)
- Owner: `ValleyMetro_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
