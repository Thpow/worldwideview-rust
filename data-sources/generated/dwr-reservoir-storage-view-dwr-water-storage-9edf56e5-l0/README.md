# DWR Reservoir Storage View — DWR Water Storage

WorldWideView Rust data-source package for `arcgis.9edf56e59e1b.l0`.

ArcGIS FeatureServer layer 'DWR_Water_Storage' from 'DWR Reservoir Storage View'. DWR Reservoir Levels from CA Data Exchange Center.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9edf56e59e1b4281bed03a6a6cb1ba05
- Service: https://services.arcgis.com/BLN4oKB0N1YSgvY8/arcgis/rest/services/DWR_Reservoir_Storage_View/FeatureServer
- Layer: `DWR_Water_Storage` (`esriGeometryPoint`)
- Owner: `CalOES_Scripts`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
