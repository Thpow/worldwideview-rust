# Brownfield

WorldWideView Rust data-source package for `arcgis.a54de997daaf.l0`.

ArcGIS FeatureServer layer 'Brownfield' from 'Brownfield'. A polygon feature class of the Brownfield areas within Miami-Dade County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a54de997daaf40e29df3f088e3fedb45
- Service: https://services.arcgis.com/8Pc9XBTAsYuxx9Ny/arcgis/rest/services/Brownfield_gdb/FeatureServer
- Layer: `Brownfield` (`esriGeometryPolygon`)
- Owner: `MDPublisher`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
