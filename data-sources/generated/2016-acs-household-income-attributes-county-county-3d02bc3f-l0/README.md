# 2016 ACS Household Income Attributes - County

WorldWideView Rust data-source package for `arcgis.3d02bc3f658f.l0`.

ArcGIS FeatureServer layer 'County' from '2016 ACS Household Income Attributes - County'. US County centroids with data from the American Community Survey (ACS) 2016 5-year estimates. Attributes include the count of households within various income ranges for the past 12 months, along with their margin of error. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3d02bc3f658f47dfa6eae003e3d579f6
- Service: https://services.arcgis.com/jIL9msH9OI208GCb/arcgis/rest/services/ACS_Income_5yr_County/FeatureServer
- Layer: `County` (`esriGeometryPoint`)
- Owner: `lisa_berry`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
