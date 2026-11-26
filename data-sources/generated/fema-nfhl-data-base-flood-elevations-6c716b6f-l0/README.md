# FEMA NFHL Data — Base Flood Elevations

WorldWideView Rust data-source package for `arcgis.6c716b6fb5c8.l0`.

ArcGIS FeatureServer layer 'Base Flood Elevations' from 'FEMA NFHL Data'. FEMA data for Wilson County - current as of 8/21/2026

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6c716b6fb5c848ca87be5a1ce7c5427f
- Service: https://services2.arcgis.com/0lW6bjFI0RIjy5uB/arcgis/rest/services/FEMA_NFHL_Data/FeatureServer
- Layer: `Base Flood Elevations` (`esriGeometryPolyline`)
- Owner: `jphillips`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
