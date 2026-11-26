# IR 2022 Final — Monitoring Stations

WorldWideView Rust data-source package for `arcgis.9109831661cc.l45`.

ArcGIS FeatureServer layer 'Monitoring_Stations' from 'IR_2022_Final'. These layers and tables show the results of Oregon 2022 Integrated Report.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9109831661cc4280b3b9df7cb8b2d97a
- Service: https://services.arcgis.com/uUvqNMGPm7axC2dD/arcgis/rest/services/IR_2022_Final/FeatureServer
- Layer: `Monitoring_Stations` (`esriGeometryPoint`)
- Owner: `Merrick.lesley_deq`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
