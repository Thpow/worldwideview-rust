# Amelia Earhart Flight Path Locations

WorldWideView Rust data-source package for `arcgis.a8ffb495a6d6.l1`.

ArcGIS FeatureServer layer 'FlightPathLocations' from 'Amelia Earhart Flight Path Locations'. Locations along Amelia Earhart's flight path around the world

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a8ffb495a6d64091b3339500fc884f96
- Service: https://services1.arcgis.com/VAI453sU9tG9rSmh/arcgis/rest/services/MyMapService/FeatureServer
- Layer: `FlightPathLocations` (`esriGeometryPoint`)
- Owner: `Maps.com_carto`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
