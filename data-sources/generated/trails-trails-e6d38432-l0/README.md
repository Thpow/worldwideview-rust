# Trails: Trails

WorldWideView Rust data-source package for `arcgis.e6d38432d9b4.l0`.

ArcGIS FeatureServer layer 'Trails' from 'Trails'. A line layer showing trails in King George County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e6d38432d9b44995b197a7b4e6781b58
- Service: https://services2.arcgis.com/S8zMJrpz61FbvL5t/arcgis/rest/services/Trails/FeatureServer
- Layer: `Trails` (`esriGeometryPolyline`)
- Owner: `KingGeorge`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
