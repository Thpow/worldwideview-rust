# Reference Marker: ReferenceMarker

WorldWideView Rust data-source package for `arcgis.24f6d8b61949.l0`.

ArcGIS FeatureServer layer 'ReferenceMarker' from 'Reference Marker'. Reference markers are small signs that are positioned systematically at points along state-maintained roads and highways. NYS DOT maintains a system of reference markers affixed to posts, walls, railings and other prominent physical features.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=24f6d8b6194941bcadb4db3fb26d37c1
- Service: https://services6.arcgis.com/yG5s3afENB5iO9fj/arcgis/rest/services/ReferenceMarker_view/FeatureServer
- Layer: `ReferenceMarker` (`esriGeometryPoint`)
- Owner: `maps.nyc.data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
