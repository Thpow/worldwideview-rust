# The 13 Colonies — new 13 colonies

WorldWideView Rust data-source package for `arcgis.dd8fc65cbf8b.l0`.

ArcGIS FeatureServer layer 'new_13_colonies' from 'The 13 Colonies'. The American 13 Colonies with population data from 1640-1780. Colonial government, religion, founder, and economic data are also included.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dd8fc65cbf8b4cd5b484ca99e69c580f
- Service: https://services.arcgis.com/BG6nSlhZSAWtExvp/arcgis/rest/services/new_13_colonies/FeatureServer
- Layer: `new_13_colonies` (`esriGeometryPolygon`)
- Owner: `Esri_GeoInquiry_History`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
