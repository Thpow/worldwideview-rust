# Tippett Pass — blm natl grazing allot lhs2020 shp(5)

WorldWideView Rust data-source package for `arcgis.846f293f87ea.l0`.

ArcGIS FeatureServer layer 'blm_natl_grazing_allot_lhs2020_shp(5)' from 'Tippett Pass'. The is the LHS status file. Use lhs_2020 for mapping the reconciled land health standards evaluation status map "BLM Land Health Status (2020)". The same layer is used for "LHS Failures due to Livestock (2020)", just displaying NOT MET - LIVESTOCK in black. The same file was used to give the user more attribute combinations for queries.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=846f293f87ea4d0e899d455ec2c9f7e0
- Service: https://services6.arcgis.com/xfYJHREDl2f8UUyZ/arcgis/rest/services/blm_natl_grazing_allot_lhs2020_shp(5)/FeatureServer
- Layer: `blm_natl_grazing_allot_lhs2020_shp(5)` (`esriGeometryPolygon`)
- Owner: `cainmelissaf_westernwater`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
