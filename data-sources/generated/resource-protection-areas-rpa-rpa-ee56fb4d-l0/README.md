# Resource Protection Areas RPA: RPA

WorldWideView Rust data-source package for `arcgis.ee56fb4d74a7.l0`.

ArcGIS FeatureServer layer 'RPA' from 'Resource Protection Areas RPA'. A polygon layer showing the Resource Protection Areas (RPA) in King George County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ee56fb4d74a74497b590e52029bac197
- Service: https://services2.arcgis.com/S8zMJrpz61FbvL5t/arcgis/rest/services/RPA/FeatureServer
- Layer: `RPA` (`esriGeometryPolygon`)
- Owner: `KingGeorge`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
