# NYC_Borough_Boundary: NYC_Borough_Boundary

WorldWideView Rust data-source package for `arcgis.e740addebac5.l0`.

ArcGIS FeatureServer layer 'NYC_Borough_Boundary' from 'NYC_Borough_Boundary'. The borough boundaries for New York City clipped to the shoreline.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e740addebac54632a5f216fd778af06d
- Service: https://services5.arcgis.com/GfwWNkhOj9bNBqoJ/arcgis/rest/services/NYC_Borough_Boundary/FeatureServer
- Layer: `NYC_Borough_Boundary` (`esriGeometryPolygon`)
- Owner: `DCP_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
