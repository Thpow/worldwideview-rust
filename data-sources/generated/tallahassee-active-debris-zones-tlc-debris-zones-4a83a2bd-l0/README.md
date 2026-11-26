# Tallahassee Active Debris Zones — TLC Debris Zones

WorldWideView Rust data-source package for `arcgis.4a83a2bd82a0.l0`.

ArcGIS FeatureServer layer 'TLC_Debris_Zones' from 'Tallahassee Active Debris Zones'. This feature layer displays Active Debris Management Zones for the City of Tallahassee, Florida. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4a83a2bd82a041e595e3402bf1743d5b
- Service: https://services.arcgis.com/ptvDyBs1KkcwzQNJ/arcgis/rest/services/Tallahassee_Debris_Zones/FeatureServer
- Layer: `TLC_Debris_Zones` (`esriGeometryPolygon`)
- Owner: `cakee`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
