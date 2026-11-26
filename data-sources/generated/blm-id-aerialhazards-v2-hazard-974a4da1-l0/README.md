# BLM ID Aerial Hazards — Hazard

WorldWideView Rust data-source package for `arcgis.974a4da180ad.l0`.

ArcGIS FeatureServer layer 'Hazard' from 'BLM ID AerialHazards v2'. PUBLIC VIEW - Aerial Hazards - includes: Powerlines, Visual Route Boundaries, Aerial Recreation Sites, Wind Farms, Towers, Repeaters and Base Stations, Wire Crossings, Bridges, and other misc hazards

- ArcGIS item: https://www.arcgis.com/home/item.html?id=974a4da180ad40398ae69c5c3f6dcd62
- Service: https://services3.arcgis.com/T4QMspbfLg3qTGWY/arcgis/rest/services/BLM_ID_AerialHazards_v2/FeatureServer
- Layer: `Hazard` (`esriGeometryPoint`)
- Owner: `bweihausen_nifc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
