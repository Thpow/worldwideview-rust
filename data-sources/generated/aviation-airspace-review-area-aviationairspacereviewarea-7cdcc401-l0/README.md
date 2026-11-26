# Aviation Airspace Review Area

WorldWideView Rust data-source package for `arcgis.7cdcc4014f9b.l0`.

ArcGIS FeatureServer layer 'AviationAirspaceReviewArea' from 'Aviation Airspace Review Area'. A polygon feature class that represents Airspace Review Area throughtout airport boundaries within Miami-Dade County, Florida.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7cdcc4014f9b4fb3a9c4726bfc3ebf4b
- Service: https://services.arcgis.com/8Pc9XBTAsYuxx9Ny/arcgis/rest/services/AviationAirspaceReviewArea_gdb/FeatureServer
- Layer: `AviationAirspaceReviewArea` (`esriGeometryPolygon`)
- Owner: `MDPublisher`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
