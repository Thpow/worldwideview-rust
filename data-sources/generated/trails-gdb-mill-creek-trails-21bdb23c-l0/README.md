# Mill Creek Trails

WorldWideView Rust data-source package for `arcgis.21bdb23c75fa.l0`.

ArcGIS FeatureServer layer 'Mill_Creek_Trails' from 'Trails_gdb'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=21bdb23c75fa43bbaa71f5ebfa69ec70
- Service: https://services2.arcgis.com/kDpbmuH4CGPPO6ob/arcgis/rest/services/Trails_gdb/FeatureServer
- Layer: `Mill_Creek_Trails` (`esriGeometryPolyline`)
- Owner: `esharp`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
