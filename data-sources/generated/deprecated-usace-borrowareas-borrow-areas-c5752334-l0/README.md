# USACE BorrowAreas

WorldWideView Rust data-source package for `arcgis.c57523347e68.l0`.

ArcGIS FeatureServer layer 'Borrow Areas' from 'Deprecated_USACE_BorrowAreas'. USACE Borrow Areas

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c57523347e684cfb8d302e1b4d5236eb
- Service: https://services7.arcgis.com/n1YM8pTrFmm7L4hs/arcgis/rest/services/USACE_BorrowAreas/FeatureServer
- Layer: `Borrow Areas` (`esriGeometryPolygon`)
- Owner: `usace_sam_pbr`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
