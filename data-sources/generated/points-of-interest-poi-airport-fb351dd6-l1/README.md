# Points of Interest — POI Airport

WorldWideView Rust data-source package for `arcgis.fb351dd6d4b0.l1`.

ArcGIS FeatureServer layer 'POI Airport' from 'Points of Interest'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fb351dd6d4b04331bbc9c91ad865b49e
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
