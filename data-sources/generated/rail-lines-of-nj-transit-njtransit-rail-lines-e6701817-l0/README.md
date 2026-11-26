# Rail Lines of NJ Transit — Njtransit RAIL LINES

WorldWideView Rust data-source package for `arcgis.e6701817be97.l0`.

ArcGIS FeatureServer layer 'NJTRANSIT_RAIL_LINES' from 'Rail Lines of NJ Transit'. Simplified line segments of the NJ Transit system for large-scale mapping. Each line is represented by its respective starting/ending terminals.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e6701817be974795aecc7f7a8cc42f79
- Service: https://services6.arcgis.com/M0t0HPE53pFK525U/arcgis/rest/services/NJTRANSIT_RAIL_LINES_1/FeatureServer
- Layer: `NJTRANSIT_RAIL_LINES` (`esriGeometryPolyline`)
- Owner: `NJT_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
