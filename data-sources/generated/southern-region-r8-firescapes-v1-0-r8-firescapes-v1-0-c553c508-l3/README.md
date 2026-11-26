# Southern Region (R8) Firescapes

WorldWideView Rust data-source package for `arcgis.c553c5083370.l3`.

ArcGIS FeatureServer layer 'R8 Firescapes v1.0' from 'Southern Region (R8) Firescapes v1.0'. A spatial dataset of firescapes, i.e., landscape types defined in relation to fire, its drivers, and its effects as a socioecological system. Different firescapes have distinctive implications for wildfire, prescribed fire, and their consequences for people and resources. The analysis area is all landscapes in the Southeastern United States with at

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c553c50833704521a71c492cfa4a8eb8
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/R8_Firescapes_v1_0/FeatureServer
- Layer: `R8 Firescapes v1.0` (`esriGeometryPolygon`)
- Owner: `USFSRegion08_FAM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
