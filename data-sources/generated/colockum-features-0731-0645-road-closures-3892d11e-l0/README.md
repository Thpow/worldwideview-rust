# Road Closures

WorldWideView Rust data-source package for `arcgis.3892d11eaef6.l0`.

ArcGIS FeatureServer layer 'Road Closures' from 'colockum_features_0731_0645'. Colockum Tarps Fire status map to show current fire perimeter, road closures, and evacuation boundaries.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3892d11eaef6406ba70af1cda56079c0
- Service: https://services.arcgis.com/eSnyVpqwqWBADfzp/arcgis/rest/services/colockum_features_0731_0645/FeatureServer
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
