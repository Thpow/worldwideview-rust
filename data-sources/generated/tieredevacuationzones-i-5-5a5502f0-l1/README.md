# Tiered Evacuation Zones

WorldWideView Rust data-source package for `arcgis.5a5502f00b1f.l1`.

ArcGIS FeatureServer layer 'I_5' from 'TieredEvacuationZones'. A feature layer used to store information about tiered evacuation zones.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5a5502f00b1f49b5836e1cbfe30cfb52
- Service: https://services3.arcgis.com/GUHJKBhKMcD5JjTe/arcgis/rest/services/TieredEvacuationZones_fa4d1a3d81584df79c7fb9753e39f93f/FeatureServer
- Layer: `I_5` (`esriGeometryPolyline`)
- Owner: `sstockton@Glenn`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
