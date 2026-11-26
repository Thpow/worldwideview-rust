# Urban Development Boundary (MDPublisher)

WorldWideView Rust data-source package for `arcgis.a468dc11c02f.l0`.

ArcGIS FeatureServer layer 'UrbanDevelopmentBoundary' from 'Urban Development Boundary'. A line feature class of Miami-Dade County's Urban Development Boundary(UDB) boundaries.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a468dc11c02f4467ade836947627554b
- Service: https://services.arcgis.com/8Pc9XBTAsYuxx9Ny/arcgis/rest/services/UrbanDevelopmentBoundary_gdb/FeatureServer
- Layer: `UrbanDevelopmentBoundary` (`esriGeometryPolyline`)
- Owner: `MDPublisher`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
