# Wake County Census Block Groups — USA Census BlockGroups

WorldWideView Rust data-source package for `arcgis.b79128aa63c0.l0`.

ArcGIS FeatureServer layer 'USA Census BlockGroups' from 'Wake County Census Block Groups'. This layer presents the USA 2020 Census Block Group boundaries of the United States in the 50 states and the District of Columbia. It includes total population and details of the county/parish and state in which each block group is located.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b79128aa63c04e06857d21e8397bfb01
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/USA_Census_BlockGroups/FeatureServer
- Layer: `USA Census BlockGroups` (`esriGeometryPolygon`)
- Owner: `RaleighGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
