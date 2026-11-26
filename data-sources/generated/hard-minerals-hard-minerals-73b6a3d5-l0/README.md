# Hard Minerals

WorldWideView Rust data-source package for `arcgis.73b6a3d5c666.l0`.

ArcGIS FeatureServer layer 'Hard Minerals' from 'Hard Minerals'. Updated: 11/22/26. Contains basic information about active Hard Mineral Leases (minerals other than oil & gas) issued by or through the General Land Office. The information in this layer represents a snapshot in time. As new leases are added, expired, or terminated, they are removed from the active layer.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=73b6a3d5c6664bebaea946d7ba6d847e
- Service: https://services1.arcgis.com/YWG34dhJxrbxQWdF/arcgis/rest/services/Hard_Minerals/FeatureServer
- Layer: `Hard Minerals` (`esriGeometryPolygon`)
- Owner: `TxGLOGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
