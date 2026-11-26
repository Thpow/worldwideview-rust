# Armstrong Zones

WorldWideView Rust data-source package for `arcgis.3a47646c022d.l0`.

ArcGIS FeatureServer layer 'Armstrong_Zones' from 'Armstrong Zones'. Proposed Armstrong fiber build zones.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3a47646c022d400bb2af5bd2571b0a80
- Service: https://services5.arcgis.com/hEdTQOYZgHezPJa2/arcgis/rest/services/Armstrong_Zones/FeatureServer
- Layer: `Armstrong_Zones` (`esriGeometryPolygon`)
- Owner: `sarahava`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
