# Region8 States

WorldWideView Rust data-source package for `arcgis.dadd44473147.l0`.

ArcGIS FeatureServer layer 'Region8_States' from 'Region8_States'. US states that are within USFS Region 8 as well as the Southern Research Station. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dadd444731474e0091dc031a0b8131fa
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/Region8_States/FeatureServer
- Layer: `Region8_States` (`esriGeometryPolygon`)
- Owner: `USFS_SouthernResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
