# World Glaciated Areas — Glaciated Area

WorldWideView Rust data-source package for `arcgis.9a9118e052a5.l0`.

ArcGIS FeatureServer layer 'Glaciated Area' from 'World Glaciated Areas'. Includes global glaciers and recently de-glaciated areas. Since then many mountain glaciers have either disappeared or diminished in size. This map is thus deliberately called “glaciated areas” instead of “glaciers”.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9a9118e052a547c4969d8ae89e67ab0b
- Service: https://services5.arcgis.com/XqaKEQIgV03geG0E/arcgis/rest/services/Glaciated_Areas_WFL1/FeatureServer
- Layer: `Glaciated Area` (`esriGeometryPolygon`)
- Owner: `MdFirdaus7`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
