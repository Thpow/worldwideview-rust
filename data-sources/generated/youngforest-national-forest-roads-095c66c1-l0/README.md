# YoungForest — National Forest Roads

WorldWideView Rust data-source package for `arcgis.095c66c1ef19.l0`.

ArcGIS FeatureServer layer 'National Forest Roads' from 'YoungForest'. Services used by Young Forest App. These layers will be used by the app to help hunters identify and access young forest stands within National Forest Land in Virginia. These stands are good habitat for Ruffed Grouse.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=095c66c1ef194e99ab00eaf256923037
- Service: https://services2.arcgis.com/qsZIVOgnyrsajEtb/arcgis/rest/services/YoungForest/FeatureServer
- Layer: `National Forest Roads` (`esriGeometryPolyline`)
- Owner: `VDGIF`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
