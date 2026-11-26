# Oklahoma Health Districts

WorldWideView Rust data-source package for `arcgis.8aa21860b1a7.l0`.

ArcGIS FeatureServer layer 'Oklahoma Health Districts' from 'Oklahoma Health Districts'. This feature layer delineates Oklahoma's Health Districts, integral to the Oklahoma State Department of Health (OSDH) Local Preparedness Teams (LPT). These districts are pivotal in coordinating local public health preparedness and emergency response activities, ensuring efficient resource distribution and management during public health emergencies

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8aa21860b1a74ab6b8d8e2f4b316d0c5
- Service: https://services9.arcgis.com/QeqGrHRDFO8mPwTf/arcgis/rest/services/HealthDistricts/FeatureServer
- Layer: `Oklahoma Health Districts` (`esriGeometryPolygon`)
- Owner: `sitrm_osdh`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
