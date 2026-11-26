# Population and Poverty Status 2015-2019

WorldWideView Rust data-source package for `arcgis.afb2d7e9dac2.l0`.

ArcGIS FeatureServer layer 'US' from 'Population and Poverty Status 2015-2019'. This layer contains the 2015-2019 release of data from the American Community Survey (ACS) about Population and Poverty Status. These are 5-year estimates shown by state and county.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=afb2d7e9dac244079ceb225a2277bdfa
- Service: https://services8.arcgis.com/DlJzJLOZpPXmMpWi/arcgis/rest/services/Population_and_Poverty_Status_2019/FeatureServer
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
