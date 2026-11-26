# Common Place: CommonPlace

WorldWideView Rust data-source package for `arcgis.5ae6c324eb09.l0`.

ArcGIS FeatureServer layer 'CommonPlace' from 'Common Place'. Common Places throughout NYC

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5ae6c324eb09493596aee04af3025179
- Service: https://services6.arcgis.com/yG5s3afENB5iO9fj/arcgis/rest/services/CommonPlace_view/FeatureServer
- Layer: `CommonPlace` (`esriGeometryPoint`)
- Owner: `maps.nyc.data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
