# All Indicators Tract Boundaries ACS2022 — All Indicators Tracts

WorldWideView Rust data-source package for `arcgis.126dd3c55368.l23`.

ArcGIS FeatureServer layer 'All_Indicators_Tracts' from 'All_Indicators_Tract_Boundaries_ACS2022'. All census tract data RAPT 2024. Data was taken primarily from the 2018-2022 five year ACS.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=126dd3c5536840a4bda6aa588137e063
- Service: https://services.arcgis.com/XG15cJAlne2vxtgt/arcgis/rest/services/All_Indicators_Tract_Boundaries_ACS2022/FeatureServer
- Layer: `All_Indicators_Tracts` (`esriGeometryPolygon`)
- Owner: `FEMA_HQ_Preparedness_NIC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
