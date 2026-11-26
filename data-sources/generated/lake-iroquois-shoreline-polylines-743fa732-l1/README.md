# Lake Iroquois Shoreline — Polylines

WorldWideView Rust data-source package for `arcgis.743fa7328e7a.l1`.

ArcGIS FeatureServer layer 'Polylines' from 'Lake Iroquois Shoreline'. The approximate location of the historic Lake Iroquois shoreline through Toronto.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=743fa7328e7a4be7b128327b322d53e8
- Service: https://services.arcgis.com/AtfpSdJcsnQiIRhL/arcgis/rest/services/Lake_Iroquois_Shoreline/FeatureServer
- Layer: `Polylines` (`esriGeometryPolyline`)
- Owner: `mdaffern`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
