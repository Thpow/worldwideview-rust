# CI Master Plan — Graphics Locations

WorldWideView Rust data-source package for `arcgis.6f3ab93654ad.l3`.

ArcGIS FeatureServer layer 'Graphics Locations' from 'CI Master Plan_WFL1'. Mississippi River Channel Improvement Master Plan

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6f3ab93654ad4bb98f85965d5b0579be
- Service: https://services6.arcgis.com/27cTpg5KhGu0zyjv/arcgis/rest/services/CI_Master_Plan_WFL1/FeatureServer
- Layer: `Graphics Locations` (`esriGeometryPoint`)
- Owner: `USACE_MVS_MJH`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
