# Communication Towers: CommunicationTowers

WorldWideView Rust data-source package for `arcgis.fc184df73725.l0`.

ArcGIS FeatureServer layer 'CommunicationTowers' from 'Communication Towers'. A point layer showing cell tower locations in King George County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fc184df737254309812cde6e2200bfe8
- Service: https://services2.arcgis.com/S8zMJrpz61FbvL5t/arcgis/rest/services/CommunicationTowers/FeatureServer
- Layer: `CommunicationTowers` (`esriGeometryPoint`)
- Owner: `KingGeorge`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
