# Aviation Critical Approach Zone

WorldWideView Rust data-source package for `arcgis.b1004bf89148.l0`.

ArcGIS FeatureServer layer 'AviationCriticalApproachZone' from 'Aviation Critical Approach Zone'. A polygon feature class that represents critical area approach zones (CAZ) throughtout airport boundaries within Miami-Dade County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b1004bf891484f72bf48d7bab294f591
- Service: https://services.arcgis.com/8Pc9XBTAsYuxx9Ny/arcgis/rest/services/AviationCriticalApproachZone_gdb/FeatureServer
- Layer: `AviationCriticalApproachZone` (`esriGeometryPolygon`)
- Owner: `MDPublisher`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
