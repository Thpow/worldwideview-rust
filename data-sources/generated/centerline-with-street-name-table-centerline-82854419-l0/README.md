# Centerline with Street Name Table — Centerline

WorldWideView Rust data-source package for `arcgis.82854419a160.l0`.

ArcGIS FeatureServer layer 'Centerline' from 'Centerline with Street Name Table'. Centerlines of roads throughout NYC.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=82854419a16044aaa75a038b3706235b
- Service: https://services6.arcgis.com/yG5s3afENB5iO9fj/arcgis/rest/services/Centerline_view/FeatureServer
- Layer: `Centerline` (`esriGeometryPolyline`)
- Owner: `maps.nyc.data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
