# Marine Corps Marathon Data — MCM Race Points

WorldWideView Rust data-source package for `arcgis.463f4afb561d.l1`.

ArcGIS FeatureServer layer 'MCMRacePoints' from 'Marine Corps Marathon Data'. This content supports the 50th Marine Corps Marathon (2025) Web Experience application, MCM 2025 Runner Map, and MCM 2025 Spectator and Landmarks Map.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=463f4afb561d44bcaaf2123a23251448
- Service: https://services3.arcgis.com/uriB49wQuOhO1ZVZ/arcgis/rest/services/Marine_Corps_Marathon_2025/FeatureServer
- Layer: `MCMRacePoints` (`esriGeometryPoint`)
- Owner: `AFedotova.ctr_usmc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
