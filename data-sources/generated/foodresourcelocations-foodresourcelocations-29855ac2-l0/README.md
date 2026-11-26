# Food Resource Locations

WorldWideView Rust data-source package for `arcgis.29855ac2585a.l0`.

ArcGIS FeatureServer layer 'FoodResourceLocations' from 'FoodResourceLocations'. Locations of food resources within the City of Lincoln and the surrounding area. Locations are a resource for those facing food insecurity.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=29855ac2585a48c89fa2d7a91659da28
- Service: https://services1.arcgis.com/wpJGOi6N4Rq5cqFv/arcgis/rest/services/FoodResourceLocations/FeatureServer
- Layer: `FoodResourceLocations` (`esriGeometryPoint`)
- Owner: `dbyrne@lincoln.ne.gov_LincolnNE`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
