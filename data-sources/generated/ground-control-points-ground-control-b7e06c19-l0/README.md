# Ground Control Points — Ground Control

WorldWideView Rust data-source package for `arcgis.b7e06c19c8e9.l0`.

ArcGIS FeatureServer layer 'Ground_Control' from 'Ground Control Points'. Map for ground control point collection for use in georeferencing aerial drone imagery.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b7e06c19c8e9439690f58e874f637a0f
- Service: https://services8.arcgis.com/wU8B1yHHaE2kdIET/arcgis/rest/services/Ground_Control_Points/FeatureServer
- Layer: `Ground_Control` (`esriGeometryPoint`)
- Owner: `AtlantisGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
