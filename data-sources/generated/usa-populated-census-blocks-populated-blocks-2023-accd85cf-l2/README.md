# USA Populated Census Blocks — Populated Blocks 2023

WorldWideView Rust data-source package for `arcgis.accd85cfe7d6.l2`.

ArcGIS FeatureServer layer 'Populated_Blocks_2023' from 'USA Populated Census Blocks'. This feature layer shows general locations of population and is used by the Wildfire Aware app.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=accd85cfe7d645e3aaae576aa9f470ea
- Service: https://services.arcgis.com/jIL9msH9OI208GCb/arcgis/rest/services/Populated_Blocks_2023/FeatureServer
- Layer: `Populated_Blocks_2023` (`esriGeometryPoint`)
- Owner: `jim_content`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
