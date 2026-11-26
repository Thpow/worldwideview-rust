# SDG Settlement Boundary

WorldWideView Rust data-source package for `arcgis.535f7b453f8f.l0`.

ArcGIS FeatureServer layer 'SDG_SettlementBoundary' from 'SDG_SettlementBoundary'. United Counties of SDG urban and rural settlement boundaries. Master file. Updated Iroquois boundary May 2026.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=535f7b453f8f4f58aae9699a5cc55a4a
- Service: https://services5.arcgis.com/zEv9BLFdYq38maPG/arcgis/rest/services/SDG_SettlementBoundary/FeatureServer
- Layer: `SDG_SettlementBoundary` (`esriGeometryPolygon`)
- Owner: `Sade`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
