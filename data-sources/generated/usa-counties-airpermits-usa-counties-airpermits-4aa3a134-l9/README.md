# USA Counties AirPermits

WorldWideView Rust data-source package for `arcgis.4aa3a13425bb.l9`.

ArcGIS FeatureServer layer 'USA_Counties_AirPermits' from 'USA_Counties_AirPermits'. This layer display air permits density across the Virginia's counties 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4aa3a13425bb4257ba73df10fb779ed1
- Service: https://services3.arcgis.com/mTaShYKffyWc5uRb/arcgis/rest/services/USA_Counties_AirPermits/FeatureServer
- Layer: `USA_Counties_AirPermits` (`esriGeometryPolygon`)
- Owner: `ashabab@pecva.org_piedmont`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
