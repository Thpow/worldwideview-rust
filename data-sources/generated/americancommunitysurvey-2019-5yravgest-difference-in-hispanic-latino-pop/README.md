# American Community Survey 2019 5yrAvgEst

WorldWideView Rust data-source package for `arcgis.abba5fe38a03.l0`.

ArcGIS FeatureServer layer 'Difference in Hispanic/Latino Population 2010-2019' from 'AmericanCommunitySurvey_2019_5yrAvgEst'. US Census Bureau American Community Survey 5yr Average Estimates, tract geography for select demographic variables.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=abba5fe38a034f80a274a66ab227dadc
- Service: https://services5.arcgis.com/x7DNZL1YqNQVNykA/arcgis/rest/services/AmericanCommunitySurvey_2019_5yrAvgEst/FeatureServer
- Layer: `Difference in Hispanic/Latino Population 2010-2019` (`esriGeometryPolygon`)
- Owner: `harperb_AGO`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
