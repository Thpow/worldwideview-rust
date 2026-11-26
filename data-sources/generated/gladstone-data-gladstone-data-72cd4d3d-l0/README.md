# Gladstone data

WorldWideView Rust data-source package for `arcgis.72cd4d3dcdc4.l0`.

ArcGIS FeatureServer layer 'Gladstone_data' from 'Gladstone_data'. AEIP data and report for council storm tide evacuation zones.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=72cd4d3dcdc44acca9e90ff6ce13e14b
- Service: https://services1.arcgis.com/vkTwD8kHw2woKBqV/arcgis/rest/services/Gladstone_data/FeatureServer
- Layer: `Gladstone_data` (`esriGeometryPolygon`)
- Owner: `SDCCPlanning_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
