# Wind Farm Suit Starting Data — Turbines Projected

WorldWideView Rust data-source package for `arcgis.2d86e05dddab.l1`.

ArcGIS FeatureServer layer 'TurbinesProjected' from 'WindFarmSuitStartingData_WFL1'. Study area with wind power, turbines, roads, power lines and protected areas needed for suitability.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2d86e05dddab41fdb5b8c8b111be4617
- Service: https://services3.arcgis.com/0OPQIK59PJJqLK0A/arcgis/rest/services/WindFarmSuitStartingData_WFL1/FeatureServer
- Layer: `TurbinesProjected` (`esriGeometryPoint`)
- Owner: `hrobbin3_asu`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
