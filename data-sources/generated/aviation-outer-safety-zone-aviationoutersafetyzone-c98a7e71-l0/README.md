# Aviation Outer Safety Zone

WorldWideView Rust data-source package for `arcgis.c98a7e711d8a.l0`.

ArcGIS FeatureServer layer 'AviationOuterSafetyZone' from 'Aviation Outer Safety Zone'. A polygon feature class that represents Outer Safety Zones (OSZ) throughtout airport boundaries within Miami-Dade County, Florida.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c98a7e711d8a4aa683b78acfb69e3191
- Service: https://services.arcgis.com/8Pc9XBTAsYuxx9Ny/arcgis/rest/services/AviationOuterSafetyZone_gdb/FeatureServer
- Layer: `AviationOuterSafetyZone` (`esriGeometryPolygon`)
- Owner: `MDPublisher`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
