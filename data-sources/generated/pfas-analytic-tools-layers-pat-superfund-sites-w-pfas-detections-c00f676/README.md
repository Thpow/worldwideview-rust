# PFAS Analytic Tools Layers — PAT Superfund Sites w PFAS Detections

WorldWideView Rust data-source package for `arcgis.c00f6761c775.l2`.

ArcGIS FeatureServer layer 'PAT_Superfund_Sites_w_PFAS_Detections' from 'PFAS Analytic Tools Layers'. Datasets that support EPA’s PFAS Analytic Tools Application on the Enforcement and Compliance History Online Website.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c00f6761c77545478a920bf614b84712
- Service: https://services.arcgis.com/cJ9YHowT8TU7DUyn/arcgis/rest/services/PFAS_Analytic_Tools_Layers/FeatureServer
- Layer: `PAT_Superfund_Sites_w_PFAS_Detections` (`esriGeometryPoint`)
- Owner: `EPA_GEO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
