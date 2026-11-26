# Canal

WorldWideView Rust data-source package for `arcgis.ce5f90fd95d8.l0`.

ArcGIS FeatureServer layer 'Canal' from 'Canal'. A line feature class representing the Miami-Dade County canal resource coverages across Miami-Dade County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ce5f90fd95d8472d85d8be6b434f890a
- Service: https://services.arcgis.com/8Pc9XBTAsYuxx9Ny/arcgis/rest/services/Canal_gdb/FeatureServer
- Layer: `Canal` (`esriGeometryPolyline`)
- Owner: `MDPublisher`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
