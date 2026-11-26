# County US50 Livestock

WorldWideView Rust data-source package for `arcgis.43ae511c3131.l0`.

ArcGIS FeatureServer layer 'County_US50_Livestock' from 'County_US50_Livestock'. US counties in the 50 states with livestock headcounts (cattle and calves, hogs, broilers, layers, turkeys, sheep and lambs, goats) derived from NASS 2017 census 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=43ae511c31314b32a1b91a239b8c826d
- Service: https://services1.arcgis.com/jWQlP64OuwDh6GGX/arcgis/rest/services/County_US50_Livestock/FeatureServer
- Layer: `County_US50_Livestock` (`esriGeometryPolygon`)
- Owner: `OKStateGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
