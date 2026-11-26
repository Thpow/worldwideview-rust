# BOG Well Paths

WorldWideView Rust data-source package for `arcgis.e9b367b45eb2.l1`.

ArcGIS FeatureServer layer 'BOG Well Paths' from 'BOG Well Paths'. Oil and Gas well paths in the state of Montana administered by the DNRC Board of Oil & Gas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e9b367b45eb248b1b9d704be8a3d4237
- Service: https://services2.arcgis.com/DRQySz3VhPgOv7Bo/arcgis/rest/services/BOG_Well_Paths/FeatureServer
- Layer: `BOG Well Paths` (`esriGeometryPolyline`)
- Owner: `MontanaDNRC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
