# Statewide Map Public Files — Affordable Housing

WorldWideView Rust data-source package for `arcgis.729835e6aab8.l0`.

ArcGIS FeatureServer layer 'AffordableHousing' from 'StatewideMapPublicFiles'. The data collected here is for the purposes of determining broadband needs across Washington State. NoaNet is a public-benefit telecommunications organization that supplies solutions and resources for all aspects of broadband and telecom projects to serve Washington State. It is our hope that by collecting and providing this data to the public, we 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=729835e6aab84fb58a6c97c5e684fd2e
- Service: https://services8.arcgis.com/M6FVSymJ2XsnL91N/arcgis/rest/services/StatewideMapPublicFiles/FeatureServer
- Layer: `AffordableHousing` (`esriGeometryPoint`)
- Owner: `andrew.wuest@noanet.net_NoaNet`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
