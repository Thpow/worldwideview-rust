# Oklahoma Health Regions

WorldWideView Rust data-source package for `arcgis.e87844f00d65.l0`.

ArcGIS FeatureServer layer 'Oklahoma Health Regions' from 'Oklahoma Health Regions'. This map layer delineates Oklahoma's Health Regions, integral to the Regional Medical Response System (RMRS). These regions are pivotal in coordinating statewide healthcare preparedness and emergency response activities, ensuring efficient resource distribution and management during public health emergencies.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e87844f00d654524913f0db22ee06665
- Service: https://services9.arcgis.com/QeqGrHRDFO8mPwTf/arcgis/rest/services/Health_Regions/FeatureServer
- Layer: `Oklahoma Health Regions` (`esriGeometryPolygon`)
- Owner: `sitrm_osdh`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
