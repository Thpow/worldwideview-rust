# 2016 ACS Household Income Attributes - Tract — Tract Centroids

WorldWideView Rust data-source package for `arcgis.9c86eeb5ddac.l0`.

ArcGIS FeatureServer layer 'Tract Centroids ' from '2016 ACS Household Income Attributes - Tract'. US census tract centroids with data from the American Community Survey (ACS) 2016 5-year estimates. Attributes include the count of households within various income ranges for the past 12 months, along with their margin of error.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9c86eeb5ddac4e6a9f6684539222dfd0
- Service: https://services.arcgis.com/jIL9msH9OI208GCb/arcgis/rest/services/ACS_Income_2016_5yr/FeatureServer
- Layer: `Tract Centroids ` (`esriGeometryPoint`)
- Owner: `lisa_berry`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
