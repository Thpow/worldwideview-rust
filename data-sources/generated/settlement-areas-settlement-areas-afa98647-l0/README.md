# Settlement Areas: Settlement_Areas

WorldWideView Rust data-source package for `arcgis.afa986479f44.l0`.

ArcGIS FeatureServer layer 'Settlement_Areas' from 'Settlement Areas'. This polygon layer shows the settlement areas as outlined in the Comprehensive Plan.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=afa986479f444f83852ac3083d41d643
- Service: https://services2.arcgis.com/S8zMJrpz61FbvL5t/arcgis/rest/services/Settlement_Areas/FeatureServer
- Layer: `Settlement_Areas` (`esriGeometryPolygon`)
- Owner: `KingGeorge`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
