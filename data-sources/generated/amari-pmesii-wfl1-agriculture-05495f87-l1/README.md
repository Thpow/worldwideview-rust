# Amari Pmesii — Agriculture

WorldWideView Rust data-source package for `arcgis.05495f87ce64.l1`.

ArcGIS FeatureServer layer 'Agriculture' from 'Amari PMESII WFL1'. Amari PMESII

- ArcGIS item: https://www.arcgis.com/home/item.html?id=05495f87ce644e73bd820cedd8566ba5
- Service: https://services8.arcgis.com/l5y3Vt2v5EQrESk5/arcgis/rest/services/Amari_WFL1/FeatureServer
- Layer: `Agriculture` (`esriGeometryPoint`)
- Owner: `keith.a.french.ctr_tradoc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
