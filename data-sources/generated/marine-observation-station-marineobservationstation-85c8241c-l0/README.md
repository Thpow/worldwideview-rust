# Marine Observation Station

WorldWideView Rust data-source package for `arcgis.85c8241c29ad.l0`.

ArcGIS FeatureServer layer 'MarineObservationStation' from 'Marine Observation Station'. A point feature class that identifies buoy locations according to the National Data Buoy Centers program that are located near Miami-Dade County waters. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=85c8241c29ad4088ba820028f753a476
- Service: https://services.arcgis.com/8Pc9XBTAsYuxx9Ny/arcgis/rest/services/MarineObservationStation_gdb/FeatureServer
- Layer: `MarineObservationStation` (`esriGeometryPoint`)
- Owner: `MDPublisher`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
