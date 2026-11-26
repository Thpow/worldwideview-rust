# Statistical Neighborhood — ADMN Neighborhood A

WorldWideView Rust data-source package for `arcgis.3e57d472afbf.l13`.

ArcGIS FeatureServer layer 'ADMN_NEIGHBORHOOD_A' from 'Statistical Neighborhood'. Many city agencies, such as the Denver Police Department and others, continue to use Statistical Neighborhoods as a convenient way of comparing one geographic area to another over time.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3e57d472afbf4326867c1a4c9d4e7c91
- Service: https://services1.arcgis.com/zdB7qR0BtYrg0Xpl/arcgis/rest/services/ODC_ADMN_NEIGHBORHOOD_A/FeatureServer
- Layer: `ADMN_NEIGHBORHOOD_A` (`esriGeometryPolygon`)
- Owner: `The_City_and_County_of_Denver`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
