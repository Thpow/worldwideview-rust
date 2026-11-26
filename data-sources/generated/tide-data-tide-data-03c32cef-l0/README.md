# Tide Data

WorldWideView Rust data-source package for `arcgis.03c32cef2333.l0`.

ArcGIS FeatureServer layer 'Tide data' from 'Tide Data'. Data in the Classroom Grade 6-12 classroom curriculum on investigating sea level

- ArcGIS item: https://www.arcgis.com/home/item.html?id=03c32cef2333496a887b852951ecb242
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/tidedata/FeatureServer
- Layer: `Tide data` (`esriGeometryPoint`)
- Owner: `dataintheclassroom_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
