# 2023 Map

WorldWideView Rust data-source package for `arcgis.510cb22a740f.l0`.

ArcGIS FeatureServer layer '2023_Map_v2' from '2023 Map'. 2023 Search and Rescue Satellite Aided Tracking (SARSAT) Saves Feature Layer (from CSV). Depicts all SARSAT Saves from 2023 in the U.S. Search and Rescue Region.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=510cb22a740f4392abf0eb28ca205bcc
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/2023_Map_v2/FeatureServer
- Layer: `2023_Map_v2` (`esriGeometryPoint`)
- Owner: `ops.sarsat_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
