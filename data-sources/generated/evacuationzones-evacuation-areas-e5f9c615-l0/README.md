# Evacuation Zones — Evacuation Areas

WorldWideView Rust data-source package for `arcgis.e5f9c6151493.l0`.

ArcGIS FeatureServer layer 'Evacuation Areas' from 'EvacuationZones'. Evac Zones

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e5f9c615149349ba92fa2acd3f12cac3
- Service: https://services.arcgis.com/9scQWTgPOi3GxJRr/arcgis/rest/services/EvacuationZones/FeatureServer
- Layer: `Evacuation Areas` (`esriGeometryPolygon`)
- Owner: `Effingham_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
