# Schools (davidyoke)

WorldWideView Rust data-source package for `arcgis.e66246902957.l19`.

ArcGIS FeatureServer layer 'Schools' from 'Schools'. Active schools in Dekalb County, Georgia, detailing locations, capacities, and educational programs to support school planning and community information.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e66246902957420fb2a28e5639c0368d
- Service: https://services3.arcgis.com/3TzhpgpIaE4cOUGc/arcgis/rest/services/schools/FeatureServer
- Layer: `Schools` (`esriGeometryPoint`)
- Owner: `davidyoke`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
