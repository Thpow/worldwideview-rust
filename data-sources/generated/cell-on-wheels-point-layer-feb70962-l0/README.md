# Cell On Wheels — Point layer

WorldWideView Rust data-source package for `arcgis.feb709626e0b.l0`.

ArcGIS FeatureServer layer 'Point layer' from 'Cell On Wheels'. Cell On Wheels (COW) locations. Portable cell towers for Public Safety Power Shutoff, initiated October 7, 2019.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=feb709626e0b41e69cb2d1e4b7374cec
- Service: https://services1.arcgis.com/P5Mv5GY5S66M8Z1Q/arcgis/rest/services/Cell_On_Wheels/FeatureServer
- Layer: `Point layer` (`esriGeometryPoint`)
- Owner: `eocgisfc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
