# Target Urban Area

WorldWideView Rust data-source package for `arcgis.3976a2936212.l0`.

ArcGIS FeatureServer layer 'TargetUrbanArea' from 'Target Urban Area'. A polygon feature class of the Target Urban Areas within Miami-Dade County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3976a29362124384abda36adc81e8318
- Service: https://services.arcgis.com/8Pc9XBTAsYuxx9Ny/arcgis/rest/services/TargetUrbanArea_gdb/FeatureServer
- Layer: `TargetUrbanArea` (`esriGeometryPolygon`)
- Owner: `MDPublisher`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
