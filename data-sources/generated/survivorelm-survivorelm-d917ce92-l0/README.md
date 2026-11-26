# SurvivorElm

WorldWideView Rust data-source package for `arcgis.d917ce928a21.l0`.

ArcGIS FeatureServer layer 'SurvivorElm' from 'SurvivorElm'. Feature layer for the Northern Research Station's "Survivor Elm" project. For more information, please visit https://www.fs.usda.gov/research/nrs/programs/restoration

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d917ce928a2146d3a59fdf7f5c47dd46
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/service_88b9361498124afd8367d7f6655ac094/FeatureServer
- Layer: `SurvivorElm` (`esriGeometryPoint`)
- Owner: `USFSNorthResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
