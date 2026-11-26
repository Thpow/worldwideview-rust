# Disc golf flight paths — flight path

WorldWideView Rust data-source package for `arcgis.6bd0e697550a.l0`.

ArcGIS FeatureServer layer 'flight_path' from 'Disc golf flight paths'. flight paths for disc golf course

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6bd0e697550a4f1d99c3db9260d651f5
- Service: https://services8.arcgis.com/AFmms6ZaYBqCn2O3/arcgis/rest/services/Disc_golf_flight_paths/FeatureServer
- Layer: `flight_path` (`esriGeometryPolyline`)
- Owner: `public-works`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
