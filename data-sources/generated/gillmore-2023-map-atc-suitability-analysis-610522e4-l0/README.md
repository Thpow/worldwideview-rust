# Gillmore 2023 Map ATC — Suitability Analysis

WorldWideView Rust data-source package for `arcgis.610522e41692.l0`.

ArcGIS FeatureServer layer 'Suitability Analysis' from 'Gillmore_2023_Map_ATC'. Suitability analysis for air traffic controller. Employment based on 2021 data from the Bureau of Labor Statistics and the U.S. Census Bureau. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=610522e41692415898516c3ff48e0f02
- Service: https://services.arcgis.com/GL0fWlNkwysZaKeV/arcgis/rest/services/Gillmore_2023_Map_ATC/FeatureServer
- Layer: `Suitability Analysis` (`esriGeometryPolygon`)
- Owner: `tg19@illinois.edu_UnivofIllinois_1190444167`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
