# Navaid System (kyamashita webgis)

WorldWideView Rust data-source package for `arcgis.427ef701f4bc.l0`.

ArcGIS FeatureServer layer 'NavaidSystem' from 'NavaidSystem'. Navaid System of the United States, Puerto Rico, and Virgin Island’s Aeronautical Information Services.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=427ef701f4bc4dc8b952f05ebc3e651c
- Service: https://services9.arcgis.com/cdccLpR4yujbZ02J/arcgis/rest/services/NavaidSystem/FeatureServer
- Layer: `NavaidSystem` (`esriGeometryPoint`)
- Owner: `kyamashita_webgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
