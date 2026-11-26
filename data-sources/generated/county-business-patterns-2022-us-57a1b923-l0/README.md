# County Business Patterns 2022: US

WorldWideView Rust data-source package for `arcgis.57a1b9237308.l0`.

ArcGIS FeatureServer layer 'US' from 'County Business Patterns 2022'. This layer contains the 2022 release of data from the U.S. Census Bureau’s County Business Patterns (CBP) program, which includes data on employer businesses by 2- thru 6-digit North American Industry Classification System (NAICS) industry.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=57a1b923730842feaeb3202e1f020775
- Service: https://services8.arcgis.com/DlJzJLOZpPXmMpWi/arcgis/rest/services/CBP_2022/FeatureServer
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
