# WFC eDNA Results (qPCR) — WFC eDNA qPCR Public

WorldWideView Rust data-source package for `arcgis.d85621e43247.l1`.

ArcGIS FeatureServer layer 'WFC_eDNA_qPCR_Public' from 'WFC eDNA  Results (qPCR)'. This point layer represents locations where environmental DNA (eDNA) samples were collected by Wild Fish Conservancy (WFC) and analyzed by the U.S. Forest Service National Genomics Center at the Rocky Mountain Research Station (RMRS) using quantitative PCR (qPCR). The results include detections of fish and freshwater mussel DNA.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d85621e432474ab8b37c58164e50f541
- Service: https://services1.arcgis.com/yIQYYlo4oilLcDsy/arcgis/rest/services/WFC_eDNA_qPCR_Results/FeatureServer
- Layer: `WFC_eDNA_qPCR_Public` (`esriGeometryPoint`)
- Owner: `wfc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
