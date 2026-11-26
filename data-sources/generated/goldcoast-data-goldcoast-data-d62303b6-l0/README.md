# GoldCoast data

WorldWideView Rust data-source package for `arcgis.d62303b646c0.l0`.

ArcGIS FeatureServer layer 'GoldCoast_data' from 'GoldCoast_data'. AEIP data and report for council storm tide inundation zones.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d62303b646c04da29adc7ab7a7428ac5
- Service: https://services1.arcgis.com/vkTwD8kHw2woKBqV/arcgis/rest/services/GoldCoast_data/FeatureServer
- Layer: `GoldCoast_data` (`esriGeometryPolygon`)
- Owner: `SDCCPlanning_Admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
