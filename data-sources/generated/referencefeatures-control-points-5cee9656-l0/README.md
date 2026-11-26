# Reference Features — Control Points

WorldWideView Rust data-source package for `arcgis.5cee965665aa.l0`.

ArcGIS FeatureServer layer 'Control Points' from 'ReferenceFeatures'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5cee965665aa4794b0dceac7e8cd1698
- Service: https://services2.arcgis.com/2rIG17xLqeJd2jOX/arcgis/rest/services/ReferenceFeatures/FeatureServer
- Layer: `Control Points` (`esriGeometryPoint`)
- Owner: `evansone_CODB`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
