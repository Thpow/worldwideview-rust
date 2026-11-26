# Greene Static — Fire Stations

WorldWideView Rust data-source package for `arcgis.e2155150454e.l4`.

ArcGIS FeatureServer layer 'Fire_Stations' from 'GreeneStatic'. GreeneStatic

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e2155150454e48cc84c42ae5cc74f82f
- Service: https://services3.arcgis.com/nJbIFHiSnaX0z0hS/arcgis/rest/services/GreeneStatic/FeatureServer
- Layer: `Fire_Stations` (`esriGeometryPoint`)
- Owner: `tpenegar`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
