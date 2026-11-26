# Traffic Cameras: cameras

WorldWideView Rust data-source package for `arcgis.c4063f200a7b.l0`.

ArcGIS FeatureServer layer 'cameras' from 'Traffic Cameras'. Iowa Department of Transportation Cameras

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c4063f200a7b4da5826e2ac86c677cf5
- Service: https://services.arcgis.com/8lRhdTsQyJpO52F1/arcgis/rest/services/Traffic_Cameras_View/FeatureServer
- Layer: `cameras` (`esriGeometryPoint`)
- Owner: `IowaDOT_OTO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
