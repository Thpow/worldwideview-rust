# 2024 Map

WorldWideView Rust data-source package for `arcgis.67aea3fbbef3.l0`.

ArcGIS FeatureServer layer '2024_Map' from '2024 Map'. 2024 Search and Rescue Satellite Aided Tracking (SARSAT) Saves Layer (from CSV). Depicts all SARSAT Saves from 2024 in the U.S. Search and Rescue Region.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=67aea3fbbef346bba033776854a1e3f3
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/2024_Map/FeatureServer
- Layer: `2024_Map` (`esriGeometryPoint`)
- Owner: `ops.sarsat_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
