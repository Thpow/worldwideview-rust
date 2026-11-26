# BC Ars — Concrete Modules

WorldWideView Rust data-source package for `arcgis.ca337fd394ea.l0`.

ArcGIS FeatureServer layer 'Concrete_Modules' from 'BC_ARs'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ca337fd394ea4ee9aa13aa0ad94bada4
- Service: https://services.arcgis.com/JMAJrTsHNLrSsWf5/arcgis/rest/services/BC_ARs/FeatureServer
- Layer: `Concrete_Modules` (`esriGeometryPoint`)
- Owner: `arobins_BCGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
