# Base Water — Wells

WorldWideView Rust data-source package for `arcgis.fe65293334af.l3`.

ArcGIS FeatureServer layer 'Wells' from 'Base Water'. Water utilities

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fe65293334af4e099ca5b4705f1e957f
- Service: https://services6.arcgis.com/xfm0cFP0ktvX4bq3/arcgis/rest/services/Water/FeatureServer
- Layer: `Wells` (`esriGeometryPoint`)
- Owner: `CityofRidgefield`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
