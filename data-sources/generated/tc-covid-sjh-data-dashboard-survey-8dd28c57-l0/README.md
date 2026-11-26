# TC COVID SJH Data dashboard — survey

WorldWideView Rust data-source package for `arcgis.8dd28c572f73.l0`.

ArcGIS FeatureServer layer 'survey' from 'TC COVID SJH Data_dashboard'. Dashboard view of Survey123 entered data for St. John's Health.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8dd28c572f73400284501b6d8afbd149
- Service: https://services9.arcgis.com/6ukHJ1QHS9lvQoRO/arcgis/rest/services/TC_COVID_SJH_Data_dashboard/FeatureServer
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
