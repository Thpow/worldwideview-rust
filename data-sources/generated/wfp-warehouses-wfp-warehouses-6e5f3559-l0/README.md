# WFP Warehouses

WorldWideView Rust data-source package for `arcgis.6e5f35593dfb.l0`.

ArcGIS FeatureServer layer 'WFP Warehouses' from 'WFP_Warehouses'. This layer contains the locations of World Food Programme (WFP) food distribution warehouses around the planet.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6e5f35593dfb4332bdf940308805b922
- Service: https://services.arcgis.com/nzS0F0zdNLvs7nc8/arcgis/rest/services/WFP_Warehouses/FeatureServer
- Layer: `WFP Warehouses` (`esriGeometryPoint`)
- Owner: `StoryMaps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
