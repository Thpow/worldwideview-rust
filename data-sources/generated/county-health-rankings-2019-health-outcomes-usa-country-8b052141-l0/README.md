# County Health Rankings 2019 - Health Outcomes — USA Country

WorldWideView Rust data-source package for `arcgis.8b0521412176.l0`.

ArcGIS FeatureServer layer 'USA_Country' from 'County Health Rankings 2019 - Health Outcomes'. This feature service contains 2019 County Health Rankings - Health Outcomes data for nation, state, and county levels.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8b05214121764558a6b5374225cd3b23
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/County_Health_Rankings_2019__Health_Outcomes/FeatureServer
- Layer: `USA_Country` (`esriGeometryPolygon`)
- Owner: `esri_demographics`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
