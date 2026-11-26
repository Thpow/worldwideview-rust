# Transportation in the United States — Primary Roads Interstates 5M scale

WorldWideView Rust data-source package for `arcgis.1414372e7945.l0`.

ArcGIS FeatureServer layer 'Primary_Roads_Interstates_5M_scale' from 'Transportation in the United States'. As of 2020, the United States had approximately 6,715,088 kilometers (4,172,562 miles) of public roads and about 181,148 kilometers (112,560 miles) of railroads moving people and the things we use daily.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1414372e794545f5814539d1d0c7b4d1
- Service: https://services2.arcgis.com/FiaPA4ga0iQKduv3/arcgis/rest/services/Transportation_v1/FeatureServer
- Layer: `Primary_Roads_Interstates_5M_scale` (`esriGeometryPolyline`)
- Owner: `mm.atlas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
