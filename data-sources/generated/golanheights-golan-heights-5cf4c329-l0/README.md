# GolanHeights: Golan Heights

WorldWideView Rust data-source package for `arcgis.5cf4c3293812.l0`.

ArcGIS FeatureServer layer 'Golan Heights' from 'GolanHeights'. Golan Heights. Updated to match ESRI's Living Atlas borders as of February 17, 2025

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5cf4c32938124d959cac026e0b88379a
- Service: https://services5.arcgis.com/SaBe5HMtmnbqSWlu/arcgis/rest/services/GolanHeights/FeatureServer
- Layer: `Golan Heights` (`esriGeometryPolygon`)
- Owner: `gbarros_understandingwar`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
