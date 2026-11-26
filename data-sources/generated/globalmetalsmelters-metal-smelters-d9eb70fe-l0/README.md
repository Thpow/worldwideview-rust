# Global Metal Smelters

WorldWideView Rust data-source package for `arcgis.d9eb70fe7382.l0`.

ArcGIS FeatureServer layer 'Metal Smelters' from 'GlobalMetalSmelters'. Mines and mining facilities around the world.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d9eb70fe73824f30aa3f8a8794e54c21
- Service: https://services.arcgis.com/BG6nSlhZSAWtExvp/arcgis/rest/services/GlobalMetalSmelters/FeatureServer
- Layer: `Metal Smelters` (`esriGeometryPoint`)
- Owner: `Esri_TESS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
