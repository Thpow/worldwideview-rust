# School — Schools

WorldWideView Rust data-source package for `arcgis.9540d29d70ab.l0`.

ArcGIS FeatureServer layer 'Schools' from 'School'. School (private, public, secondary, etc.) locations in New York City. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9540d29d70ab49238ed82452f11b84bc
- Service: https://services6.arcgis.com/yG5s3afENB5iO9fj/arcgis/rest/services/School/FeatureServer
- Layer: `Schools` (`esriGeometryPoint`)
- Owner: `maps.nyc.data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
