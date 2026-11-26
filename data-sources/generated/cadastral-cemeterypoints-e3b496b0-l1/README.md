# Cadastral — Cemetery Points

WorldWideView Rust data-source package for `arcgis.e3b496b04392.l1`.

ArcGIS FeatureServer layer 'CemeteryPoints' from 'Cadastral'. Cadastral Layers for Chesterfield County

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e3b496b0439246038be7b3d552249ac3
- Service: https://services3.arcgis.com/TsynfzBSE6sXfoLq/arcgis/rest/services/Cadastral/FeatureServer
- Layer: `CemeteryPoints` (`esriGeometryPoint`)
- Owner: `ChesterfieldVA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
