# Collisions: Collisions

WorldWideView Rust data-source package for `arcgis.fb0a496e1789.l0`.

ArcGIS FeatureServer layer 'Collisions' from 'Collisions'. Collision data on the road network reported to the police for the last 5 years.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=fb0a496e17894800974247e1d37a2643
- Service: https://services-eu1.arcgis.com/9MmxkLJT84uEwsJx/arcgis/rest/services/Collisions/FeatureServer
- Layer: `Collisions` (`esriGeometryPoint`)
- Owner: `LCCOpenData`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
