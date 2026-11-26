# Ward — Wards

WorldWideView Rust data-source package for `arcgis.04a102f180dd.l0`.

ArcGIS FeatureServer layer 'Wards' from 'Ward'. Wards as per the latest ward boundary review from City Clerks, Vaughan

- ArcGIS item: https://www.arcgis.com/home/item.html?id=04a102f180dd48b5a1e98d93e8baf289
- Service: https://services2.arcgis.com/9LnN9037wYhPG904/arcgis/rest/services/Ward/FeatureServer
- Layer: `Wards` (`esriGeometryPolygon`)
- Owner: `planning.gis_vaughan`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
