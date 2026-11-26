# DMA Outlines

WorldWideView Rust data-source package for `arcgis.6a935063a307.l0`.

ArcGIS FeatureServer layer 'DMA_Outlines' from 'DMA_Outlines'. U.S. Designated Market Areas provide detailed boundaries that are consistent with the tract and county data sets and are effective at the national level.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6a935063a3074d7d9833a024f2e8f6c4
- Service: https://services2.arcgis.com/hBM3c6Ceu2SsKnei/arcgis/rest/services/DMA_Outlines/FeatureServer
- Layer: `DMA_Outlines` (`esriGeometryPolygon`)
- Owner: `cfa_realestate`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
