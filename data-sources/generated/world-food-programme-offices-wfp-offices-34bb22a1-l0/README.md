# World Food Programme Offices — WFP Offices

WorldWideView Rust data-source package for `arcgis.34bb22a13afa.l0`.

ArcGIS FeatureServer layer 'WFP Offices' from 'World Food Programme Offices'. This layer contains the locations of World Food Programme (WFP) offices around the planet.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=34bb22a13afa483c93134baba2bc8749
- Service: https://services.arcgis.com/nzS0F0zdNLvs7nc8/arcgis/rest/services/WFP_Offices/FeatureServer
- Layer: `WFP Offices` (`esriGeometryPoint`)
- Owner: `StoryMaps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
