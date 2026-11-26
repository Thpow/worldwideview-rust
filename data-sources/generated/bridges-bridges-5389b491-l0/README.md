# Bridges: Bridges

WorldWideView Rust data-source package for `arcgis.5389b491d773.l0`.

ArcGIS FeatureServer layer 'Bridges' from 'Bridges'. A line layer showing the bridges in King George County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5389b491d7734cfa9d26b6b12b8fb5a2
- Service: https://services2.arcgis.com/S8zMJrpz61FbvL5t/arcgis/rest/services/Bridges/FeatureServer
- Layer: `Bridges` (`esriGeometryPolyline`)
- Owner: `KingGeorge`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
