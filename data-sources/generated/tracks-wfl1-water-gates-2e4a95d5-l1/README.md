# Tracks — water gates

WorldWideView Rust data-source package for `arcgis.2e4a95d5eecf.l1`.

ArcGIS FeatureServer layer 'water_gates' from 'Tracks_WFL1'. A generic map intended for navigation and notes

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2e4a95d5eecf4f53bc84baff1493a6a1
- Service: https://services8.arcgis.com/KcD7vOttxiIE0CBQ/arcgis/rest/services/Tracks_WFL1/FeatureServer
- Layer: `water_gates` (`esriGeometryPoint`)
- Owner: `SanctuaryMt1`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
