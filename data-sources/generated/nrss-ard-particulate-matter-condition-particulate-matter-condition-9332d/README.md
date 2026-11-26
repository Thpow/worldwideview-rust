# NRSS ARD Particulate Matter Condition

WorldWideView Rust data-source package for `arcgis.9332dcb87d64.l0`.

ArcGIS FeatureServer layer 'Particulate_Matter_Condition' from 'NRSS ARD Particulate Matter Condition'. These features are used in the ARD Big Picture StoryMap. The layers show the conditions and trends of various air quality parameters measured at national parks.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9332dcb87d644103baa0d55d7e5ebae2
- Service: https://services1.arcgis.com/fBc8EJBxQRMcHlei/arcgis/rest/services/Particulate_Matter_Condition/FeatureServer
- Layer: `Particulate_Matter_Condition` (`esriGeometryPoint`)
- Owner: `KsienyaTaylor@nps.gov_nps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
