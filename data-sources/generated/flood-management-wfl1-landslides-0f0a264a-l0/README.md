# Flood Management — Landslides

WorldWideView Rust data-source package for `arcgis.0f0a264a62da.l0`.

ArcGIS FeatureServer layer 'Landslides' from 'Flood Management_WFL1'. Assistance for zoning administrators and floodplain managers for flood and fluvial erosion hazard areas.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0f0a264a62da4ea382b05c3dd476d133
- Service: https://services2.arcgis.com/934qKLCgD0ZN6Uo0/arcgis/rest/services/Flood_Management_WFL1/FeatureServer
- Layer: `Landslides` (`esriGeometryPoint`)
- Owner: `CentralVTRPC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
