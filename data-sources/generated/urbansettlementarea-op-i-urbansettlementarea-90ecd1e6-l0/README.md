# Urban Settlement Area OP I — Urban Settlement Area

WorldWideView Rust data-source package for `arcgis.90ecd1e66b5f.l0`.

ArcGIS FeatureServer layer 'UrbanSettlementArea' from 'UrbanSettlementArea_OP_I'. Urban Settlement Areas - Interim layer containing what is currently in place based on Ministry Approval from either 2006 or 2017. Last updated May 2026.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=90ecd1e66b5f45499a0ee01bad66dfe2
- Service: https://services5.arcgis.com/zEv9BLFdYq38maPG/arcgis/rest/services/UrbanSettlementArea_OP_I/FeatureServer
- Layer: `UrbanSettlementArea` (`esriGeometryPolygon`)
- Owner: `Sade`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
