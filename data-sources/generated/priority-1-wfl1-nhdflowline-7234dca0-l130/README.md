# Priority 1 — NHDFlowline

WorldWideView Rust data-source package for `arcgis.7234dca0ca43.l130`.

ArcGIS FeatureServer layer 'NHDFlowline' from 'Priority 1_WFL1'. SBNF

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7234dca0ca4346a3b81d2bd16838c39e
- Service: https://services6.arcgis.com/4XnW0LugjJEsZM3v/arcgis/rest/services/Priority_1_WFL1/FeatureServer
- Layer: `NHDFlowline` (`esriGeometryPolyline`)
- Owner: `sm863134_csungis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
