# Debris Flows — DebrisFlow Wasatch Front ClipBuffer

WorldWideView Rust data-source package for `arcgis.902dfa64814d.l0`.

ArcGIS FeatureServer layer 'DebrisFlow_WasatchFront_ClipBuffer' from 'Debris Flows'. A polygon layer representing a debris-flow areas for the Wasatch Front in Salt Lake County, Utah, with hazard-related attributes for planning and analysis.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=902dfa64814d447f94d66815ab88955a
- Service: https://services9.arcgis.com/XRrSFvEwSsReIxuA/arcgis/rest/services/DebrisFlow_WasatchFront_ClipBuffer/FeatureServer
- Layer: `DebrisFlow_WasatchFront_ClipBuffer` (`esriGeometryPolygon`)
- Owner: `GISMillcreek`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
