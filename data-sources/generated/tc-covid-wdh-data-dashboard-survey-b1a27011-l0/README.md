# TC COVID WDH Data dashboard — survey

WorldWideView Rust data-source package for `arcgis.b1a2701118d1.l0`.

ArcGIS FeatureServer layer 'survey' from 'TC COVID WDH Data_dashboard'. Data collected from WY Department of Health website on COVID-19 using Survey123.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b1a2701118d14dd09f41d9030f698e7e
- Service: https://services9.arcgis.com/6ukHJ1QHS9lvQoRO/arcgis/rest/services/TC_COVID_WDH_Data_dashboard/FeatureServer
- Layer: `survey` (`esriGeometryPoint`)
- Owner: `Rich_Ochs`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
