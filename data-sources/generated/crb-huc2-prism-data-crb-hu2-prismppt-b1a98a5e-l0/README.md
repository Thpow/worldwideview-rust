# CRB HUC2 PRISM Data — CRB hu2 PRISMppt

WorldWideView Rust data-source package for `arcgis.b1a98a5eefe6.l0`.

ArcGIS FeatureServer layer 'CRB_hu2_PRISMppt' from 'CRB HUC2 PRISM Data'. Colorado River Basin Boundary (HUC 2 level) with precipitation summaries sourced by PRSIM and aggregated to the HUC2 level by USGS. This layer is used as a boundary visual in the CRB Basin Drought StoryMap products.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b1a98a5eefe6417787c583f0a6a324bd
- Service: https://services.arcgis.com/v01gqwM5QqNysAAi/arcgis/rest/services/CRB_Huc2_PRISM_Data/FeatureServer
- Layer: `CRB_hu2_PRISMppt` (`esriGeometryPolygon`)
- Owner: `shouse@ios.doi.gov_USGS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
