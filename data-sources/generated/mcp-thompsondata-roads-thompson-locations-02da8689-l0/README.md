# MCP Thompson Data Roads — Thompson Locations

WorldWideView Rust data-source package for `arcgis.02da8689ceeb.l0`.

ArcGIS FeatureServer layer 'Thompson_Locations' from 'MCP_ThompsonData_Roads'. This data forms part of the mapping for the Australian Research Council-funded Linkage project Making Crime Pay (2023 - 2025)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=02da8689ceeb4d0786bb0a678515b930
- Service: https://services5.arcgis.com/3foZbDxfCo9kcPwP/arcgis/rest/services/MCP_ThompsonData_Roads/FeatureServer
- Layer: `Thompson_Locations` (`esriGeometryPoint`)
- Owner: `rtuffin_une`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
