# Settlement Areas (Official Plan) — Settlement Areas (OP)

WorldWideView Rust data-source package for `arcgis.4bbb82f7c33c.l0`.

ArcGIS FeatureServer layer 'Settlement Areas (OP)' from 'Settlement Areas (Official Plan)'. Official Plan designated Settlement Areas in the County of Lennox & Addington. These represent villages and/or hamlets.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4bbb82f7c33c468ea26cf167029a4803
- Service: https://services.arcgis.com/YmmKxwNVvLQW5zcm/arcgis/rest/services/LA_settlementArea/FeatureServer
- Layer: `Settlement Areas (OP)` (`esriGeometryPolygon`)
- Owner: `LA_County_RB`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
