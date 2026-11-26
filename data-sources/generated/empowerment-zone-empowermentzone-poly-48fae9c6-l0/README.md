# Empowerment Zone — Empowerment Zone poly

WorldWideView Rust data-source package for `arcgis.48fae9c6b94d.l0`.

ArcGIS FeatureServer layer 'EmpowermentZone_poly' from 'Empowerment Zone'. A polygon feature class of Miami-Dade County Empowerment Zone boundaries which defines poverty areas, derived from pre-selected U.S. Census Tracts.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=48fae9c6b94d4d65af9a3abe1ed80ad5
- Service: https://services.arcgis.com/8Pc9XBTAsYuxx9Ny/arcgis/rest/services/EmpowermentZonepoly_gdb/FeatureServer
- Layer: `EmpowermentZone_poly` (`esriGeometryPolygon`)
- Owner: `MDPublisher`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
