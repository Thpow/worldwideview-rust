# FEMA Region 6 Gauged Rivers — r6 rivers gauged

WorldWideView Rust data-source package for `arcgis.7a20066bc46f.l0`.

ArcGIS FeatureServer layer 'r6_rivers_gauged' from 'FEMA Region 6 Gauged Rivers'. Region 6 Rivers that are gauged.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7a20066bc46f43129b466fd79d44e8ab
- Service: https://services.arcgis.com/XG15cJAlne2vxtgt/arcgis/rest/services/r6_rivers_gauged/FeatureServer
- Layer: `r6_rivers_gauged` (`esriGeometryPolyline`)
- Owner: `FEMA_R6_Watch_FEMA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
