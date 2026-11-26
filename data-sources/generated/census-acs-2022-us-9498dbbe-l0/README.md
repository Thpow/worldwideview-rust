# CENSUS_ACS_2022: US

WorldWideView Rust data-source package for `arcgis.9498dbbe14c2.l0`.

ArcGIS FeatureServer layer 'US' from 'CENSUS_ACS_2022'. This layer contains selected data from the 2018-2022 release of the American Community Survey (ACS) 5-year data. These are 5-year estimates shown by nation, state, and county.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9498dbbe14c24cfb8c23d4dcdaf0cf7e
- Service: https://services8.arcgis.com/DlJzJLOZpPXmMpWi/arcgis/rest/services/CENSUS_ACS_2022/FeatureServer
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
