# School Districts public — Schools

WorldWideView Rust data-source package for `arcgis.83ff3424650c.l0`.

ArcGIS FeatureServer layer 'Schools' from 'SchoolDistricts_public'. A public view of the geographic extent of a school district or attendance zone and educational facilities.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=83ff3424650c4dbe973e5c76a18d9aa6
- Service: https://services.arcgis.com/10N2YvfR3dqhPYAK/arcgis/rest/services/SchoolDistricts_public/FeatureServer
- Layer: `Schools` (`esriGeometryPoint`)
- Owner: `sathompson`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
