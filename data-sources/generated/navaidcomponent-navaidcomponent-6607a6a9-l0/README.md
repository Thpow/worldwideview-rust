# Navaid Component (kyamashita webgis)

WorldWideView Rust data-source package for `arcgis.6607a6a91933.l0`.

ArcGIS FeatureServer layer 'NavaidComponent' from 'NavaidComponent'. The Navaid System Components used in the United States, Puerto Rico, and Virgin Islands.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6607a6a9193340c28e961ab1f92cd96c
- Service: https://services9.arcgis.com/cdccLpR4yujbZ02J/arcgis/rest/services/NavaidComponent/FeatureServer
- Layer: `NavaidComponent` (`esriGeometryPoint`)
- Owner: `kyamashita_webgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
