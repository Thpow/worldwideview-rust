# Aviation Runway Protection Zone

WorldWideView Rust data-source package for `arcgis.ee90a0f52abb.l0`.

ArcGIS FeatureServer layer 'AviationRunwayProtectionZone' from 'Aviation Runway Protection Zone'. A polygon feature class that represents Runway Protection Zone (RPZ) throughtout airports boundaries within Miami-Dade County, Florida.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ee90a0f52abb49b0a13d536147abad6a
- Service: https://services.arcgis.com/8Pc9XBTAsYuxx9Ny/arcgis/rest/services/AviationRunwayProtectionZone_gdb/FeatureServer
- Layer: `AviationRunwayProtectionZone` (`esriGeometryPolygon`)
- Owner: `MDPublisher`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
