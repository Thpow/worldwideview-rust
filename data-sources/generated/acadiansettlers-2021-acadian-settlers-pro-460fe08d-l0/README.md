# Acadian Settlers 2021 — Acadian settlers pro

WorldWideView Rust data-source package for `arcgis.460fe08de9df.l0`.

ArcGIS FeatureServer layer 'Acadian_settlers_pro' from 'AcadianSettlers_2021'. Locations of Acadian settlements from 1707 census. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=460fe08de9df46d8ad52fb58d1650033
- Service: https://services.arcgis.com/9PtzeAadJyclx9t7/arcgis/rest/services/AcadianSettlers_2021/FeatureServer
- Layer: `Acadian_settlers_pro` (`esriGeometryPoint`)
- Owner: `CommMappingAGOL`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
