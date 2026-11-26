# Project Connect Anti-Displacement Dashboard Data 2020 — Displacement Demographics 2020 Final

WorldWideView Rust data-source package for `arcgis.98e7a75d97d6.l0`.

ArcGIS FeatureServer layer 'Displacement_Demographics_2020_Final' from 'Project Connect Anti-Displacement Dashboard Data 2020'. This database includes data used in the Project Connect Anti-Displacement Dashboard. The file includes 2020 decennial population and housing unit counts at the Block level, combined with 2020 ACS data at the Census Tract level that was used in the 2020 Displacement Risk map. To determine displacement risk, researchers at the University of Texas con

- ArcGIS item: https://www.arcgis.com/home/item.html?id=98e7a75d97d64e68b4637b0467e1227c
- Service: https://services.arcgis.com/0L95CJ0VTaxqcmED/arcgis/rest/services/DisplacementRisk_Demographics2020/FeatureServer
- Layer: `Displacement_Demographics_2020_Final` (`esriGeometryPolygon`)
- Owner: `hpd_administrator`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
