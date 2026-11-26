# Point Of Interest — POI Airport

WorldWideView Rust data-source package for `arcgis.c021d99bc12b.l1`.

ArcGIS FeatureServer layer 'POI Airport' from 'PointOfInterest'. This layer holds all of the Point of Interest features throughout Adams County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c021d99bc12b405f9755e1bd11319ba6
- Service: https://services5.arcgis.com/cmcEK45KcVMmaCd7/arcgis/rest/services/PointOfInterest/FeatureServer
- Layer: `POI Airport` (`esriGeometryPoint`)
- Owner: `gis@co.adams.wi.us`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
