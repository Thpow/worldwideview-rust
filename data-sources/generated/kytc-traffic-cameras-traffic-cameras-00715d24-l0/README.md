# KYTC - Traffic Cameras: Traffic Cameras

WorldWideView Rust data-source package for `arcgis.00715d24d2bf.l0`.

ArcGIS FeatureServer layer 'Traffic Cameras' from 'KYTC - Traffic Cameras'. KYTC - Traffic Cameras - Locations updated nightly from on-prem - Images updated every few minutes

- ArcGIS item: https://www.arcgis.com/home/item.html?id=00715d24d2bf42e5abc1fab8a08d45eb
- Service: https://services2.arcgis.com/CcI36Pduqd0OR4W9/arcgis/rest/services/trafficCamerasCur_Prd/FeatureServer
- Layer: `Traffic Cameras` (`esriGeometryPoint`)
- Owner: `kytc.gis_KYTC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
