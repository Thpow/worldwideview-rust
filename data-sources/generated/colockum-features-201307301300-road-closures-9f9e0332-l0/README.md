# Road Closures (KitCoGIS)

WorldWideView Rust data-source package for `arcgis.9f9e03328f1b.l0`.

ArcGIS FeatureServer layer 'Road Closures' from 'colockum_features_201307301300'. Colockum Tarps Fire status map to show current fire perimeter, road closures, and evacuation boundaries.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9f9e03328f1b45adafdc420284ea9341
- Service: https://services.arcgis.com/eSnyVpqwqWBADfzp/arcgis/rest/services/colockum_features_201307301300/FeatureServer
- Layer: `Road Closures` (`esriGeometryPoint`)
- Owner: `KitCoGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
