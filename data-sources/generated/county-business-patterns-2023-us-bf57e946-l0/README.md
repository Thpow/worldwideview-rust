# County Business Patterns 2023

WorldWideView Rust data-source package for `arcgis.bf57e9469d14.l0`.

ArcGIS FeatureServer layer 'US' from 'County Business Patterns 2023'. This layer contains the 2023 release of data from the U.S. Census Bureau’s County Business Patterns (CBP) program, which includes data on employer businesses by 2- thru 6-digit North American Industry Classification System (NAICS) industry.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bf57e9469d1444608abb77879c2ca559
- Service: https://services8.arcgis.com/DlJzJLOZpPXmMpWi/arcgis/rest/services/County_Business_Patterns_2023/FeatureServer
- Layer: `US` (`esriGeometryPolygon`)
- Owner: `Census_OpenData`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
