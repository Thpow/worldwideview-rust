# Firefly Grid Lines — Land 0Deg

WorldWideView Rust data-source package for `arcgis.6d95153b210b.l1`.

ArcGIS FeatureServer layer 'Land 0Deg' from 'Firefly Grid Lines'. A cartographic graticule, clipped into discrete layers for land and ocean grid lines of latitude and longitude, for stylistic flexibility.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6d95153b210b44f3a76de7039754b71d
- Service: https://services.arcgis.com/nGt4QxSblgDfeJn9/arcgis/rest/services/Graticule/FeatureServer
- Layer: `Land 0Deg` (`esriGeometryPolyline`)
- Owner: `j_nelson`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
