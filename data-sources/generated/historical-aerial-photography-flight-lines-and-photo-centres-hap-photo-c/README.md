# Historical Aerial Photography Flight Lines and Photo Centres — HAP Photo Centres

WorldWideView Rust data-source package for `arcgis.21ae7edad9b0.l0`.

ArcGIS FeatureServer layer 'HAP_Photo_Centres' from 'Historical Aerial Photography Flight Lines and Photo Centres'. Positions of historical aerial photography flight lines and photo centres.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=21ae7edad9b040d288eeb2b23913514d
- Service: https://services-ap1.arcgis.com/ypkPEy1AmwPKGNNv/arcgis/rest/services/HAP_DAA_DIST_Mar26_gdb/FeatureServer
- Layer: `HAP_Photo_Centres` (`esriGeometryPoint`)
- Owner: `aus_digitalatlas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
