# UK SSP — Rail Infrastructure

WorldWideView Rust data-source package for `arcgis.dc25f1dd24d3.l0`.

ArcGIS FeatureServer layer 'RailInfrastructure' from 'UK SSP: Rail Infrastructure (units: railway line m/km2)'. Railway lines per area (m/km2) from the UK Climate Resilience Programme UK-SSPs project. The data is available for each Office for National Statistics Local Authority District (ONS LAD) shape simplified to a 10m resolution. This dataset forms part of the Met Office Climate Data Portal service where other datasets, help and guidance can be found: ht

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dc25f1dd24d345f988ba812574223295
- Service: https://services.arcgis.com/Lq3V5RFuTBC9I7kv/arcgis/rest/services/RailInfrastructure/FeatureServer
- Layer: `RailInfrastructure` (`esriGeometryPolygon`)
- Owner: `MetOffice_data`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
