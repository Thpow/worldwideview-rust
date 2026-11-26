# Map — Emergency Points

WorldWideView Rust data-source package for `arcgis.b79109c34476.l0`.

ArcGIS FeatureServer layer 'Emergency Points' from 'Map_WFL1'. Fourth of July fireworks plan. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b79109c3447645b1bb1ac394d22d26d1
- Service: https://services2.arcgis.com/8Jz6gNJAysC9KT9W/arcgis/rest/services/Map_WFL1/FeatureServer
- Layer: `Emergency Points` (`esriGeometryPoint`)
- Owner: `progers_roswellga`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
