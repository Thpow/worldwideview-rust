# East Montpelier WebMap Update 2018 — E911 Data

WorldWideView Rust data-source package for `arcgis.f025161ddc53.l0`.

ArcGIS FeatureServer layer 'E911_Data' from 'EastMontpelier_WebMap_Update_2018'.  East Montpelier Web Map

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f025161ddc5349ee9f8807a45b294c22
- Service: https://services2.arcgis.com/934qKLCgD0ZN6Uo0/arcgis/rest/services/EastMontpelier_WebMap_Update_2018/FeatureServer
- Layer: `E911_Data` (`esriGeometryPoint`)
- Owner: `CentralVTRPC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
