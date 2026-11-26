# TC COVID Demographics TCHD dashboard — survey

WorldWideView Rust data-source package for `arcgis.5836fd414328.l0`.

ArcGIS FeatureServer layer 'survey' from 'TC COVID Demographics TCHD_dashboard'. View layer of Survey123 feature layer showing COVID demographics for Teton County WY COVID cases. Data provided by Teton County Health Department.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5836fd414328476ab74c5965acb7e484
- Service: https://services9.arcgis.com/6ukHJ1QHS9lvQoRO/arcgis/rest/services/TC_COVID_Demographics_TCHD_dashboard/FeatureServer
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
