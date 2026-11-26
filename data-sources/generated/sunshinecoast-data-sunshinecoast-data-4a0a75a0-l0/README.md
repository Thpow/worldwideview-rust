# Sunshine Coast data

WorldWideView Rust data-source package for `arcgis.4a0a75a03905.l0`.

ArcGIS FeatureServer layer 'SunshineCoast_data' from 'SunshineCoast_data'. AEIP data and report for council storm tide evacuation zones.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4a0a75a039054a578482268264df4476
- Service: https://services1.arcgis.com/vkTwD8kHw2woKBqV/arcgis/rest/services/SunshineCoast_data/FeatureServer
- Layer: `SunshineCoast_data` (`esriGeometryPolygon`)
- Owner: `SDCCPlanning_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
