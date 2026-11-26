# AFN WebMap — City Points

WorldWideView Rust data-source package for `arcgis.2e334fc18515.l0`.

ArcGIS FeatureServer layer 'City Points' from 'AFN_WebMap_WFL1'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2e334fc18515476f95eecde72cf0ecc8
- Service: https://services5.arcgis.com/5IdnladHvLU3ymOR/arcgis/rest/services/AFN_WebMap_WFL1/FeatureServer
- Layer: `City Points` (`esriGeometryPoint`)
- Owner: `alana.kim_TRFund`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
