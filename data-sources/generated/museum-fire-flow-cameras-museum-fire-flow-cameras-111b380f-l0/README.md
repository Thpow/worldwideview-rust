# Museum Fire Flow Cameras

WorldWideView Rust data-source package for `arcgis.111b380fae42.l0`.

ArcGIS FeatureServer layer 'Museum Fire Flow Cameras' from 'Museum Fire Flow Cameras'. This layer displays the position of the cameras that provide feeds of the post-fire flooding area due to the Museum Burn Scar.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=111b380fae424a55bfb2d80a7fc335ff
- Service: https://services6.arcgis.com/l7uujk4hHifqabRB/arcgis/rest/services/Museum_Fire_Flow_Cameras_2/FeatureServer
- Layer: `Museum Fire Flow Cameras` (`esriGeometryPoint`)
- Owner: `dema.admin_AZDEMA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
