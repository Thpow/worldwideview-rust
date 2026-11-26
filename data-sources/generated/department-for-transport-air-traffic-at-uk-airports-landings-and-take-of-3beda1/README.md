# Department For Transport — Table AVI0101 LT (TfWM Open Data)

WorldWideView Rust data-source package for `arcgis.034ccf9d6c4a.l0`.

ArcGIS FeatureServer layer 'TableAVI0101LT' from 'Department For Transport: Air traffic at UK airports Landings and Take-offs'. A Point feature service created using the Landings and take off data in the TableAVI0101 provided by the Department for Transport.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=034ccf9d6c4a400e90bbdca0a9a5a730
- Service: https://services.arcgis.com/WQ9KVmV6xGGMnCiQ/arcgis/rest/services/TableAVI0101LT/FeatureServer
- Layer: `TableAVI0101LT` (`esriGeometryPoint`)
- Owner: `TfWM_Open_Data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
