# Firefly Grid Lines — GridLand

WorldWideView Rust data-source package for `arcgis.7b19a92d0c98.l0`.

ArcGIS FeatureServer layer 'GridLand' from 'Firefly Grid Lines v2'. A global cartographic graticule at any scale, clipped into discrete layers for land and ocean grid lines of latitude and longitude, for stylistic flexibility. Useful for adding a grid reference specific to land and water for any current or historical Esri map.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7b19a92d0c984a4da2e06889c2b4ea89
- Service: https://services.arcgis.com/nGt4QxSblgDfeJn9/arcgis/rest/services/Firefly_Grid/FeatureServer
- Layer: `GridLand` (`esriGeometryPolyline`)
- Owner: `j_nelson`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
