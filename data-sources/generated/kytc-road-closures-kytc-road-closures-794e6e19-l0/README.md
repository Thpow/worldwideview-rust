# KYTC - Road Closures: kytc-road-closures

WorldWideView Rust data-source package for `arcgis.794e6e19a441.l0`.

ArcGIS FeatureServer layer 'kytc-road-closures' from 'KYTC - Road Closures'. View current road closures across Kentucky, including details like direction and expected duration. KYTC provides this information to help keep travelers safe.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=794e6e19a4414e8ea6d89efd3690fffd
- Service: https://services2.arcgis.com/CcI36Pduqd0OR4W9/arcgis/rest/services/KYTC_Road_Closures/FeatureServer
- Layer: `kytc-road-closures` (`esriGeometryPolyline`)
- Owner: `KYTCBigData`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
