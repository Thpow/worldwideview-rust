# Surveyed Tornado Tracks

WorldWideView Rust data-source package for `arcgis.1382a344504f.l0`.

ArcGIS FeatureServer layer 'Surveyed Tornado Tracks' from 'Surveyed Tornado Tracks'. This layer shows surveyed tornado tracks from the March 14-16, 2025 severe weather outbreak.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1382a344504f47849cfb58ef4a3f8d8c
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/extractdamage2/FeatureServer
- Layer: `Surveyed Tornado Tracks` (`esriGeometryPolyline`)
- Owner: `kiana.briscoe_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
