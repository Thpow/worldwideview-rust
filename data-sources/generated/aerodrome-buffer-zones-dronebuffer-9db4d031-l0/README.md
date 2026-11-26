# Aerodrome Buffer Zones — DroneBuffer

WorldWideView Rust data-source package for `arcgis.9db4d03129c9.l0`.

ArcGIS FeatureServer layer 'DroneBuffer' from 'Aerodrome Buffer Zones'. 4km buffer zones for aerodromes in the Whakatane District.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9db4d03129c94e4cbdd196fcd6f17374
- Service: https://services7.arcgis.com/j6iZKHlCHnF3lABj/arcgis/rest/services/DroneBuffer/FeatureServer
- Layer: `DroneBuffer` (`esriGeometryPolygon`)
- Owner: `admin_wdc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
