# IT Assets — Location

WorldWideView Rust data-source package for `arcgis.5c41c23db035.l1`.

ArcGIS FeatureServer layer 'Location' from 'IT_Assets'. IT Assets

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5c41c23db0354348b9b5c264d105d7a0
- Service: https://services5.arcgis.com/n3pZUmozQ2ENPzlq/arcgis/rest/services/IT_Assets/FeatureServer
- Layer: `Location` (`esriGeometryPoint`)
- Owner: `KAUST_GISTeam`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
