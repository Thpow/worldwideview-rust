# Local Grown Resources — Local Grown Resource

WorldWideView Rust data-source package for `arcgis.e70af36af257.l0`.

ArcGIS FeatureServer layer 'LocalGrownResource' from 'Local Grown Resources'. Locations of local products and retailers. (HOSTED)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e70af36af2574af68f8c9bec7963b35e
- Service: https://services1.arcgis.com/GE4Idg9FL97XBa3P/arcgis/rest/services/LocalGrownResources/FeatureServer
- Layer: `LocalGrownResource` (`esriGeometryPoint`)
- Owner: `OCAGOAdmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
