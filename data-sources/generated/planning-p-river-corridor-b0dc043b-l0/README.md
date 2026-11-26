# planning p — River Corridor

WorldWideView Rust data-source package for `arcgis.b0dc043bea97.l0`.

ArcGIS FeatureServer layer 'River Corridor' from 'planning_p'. Planning and zoning layers for the City of San Angelo, including overlay districts, zoning classifications, redevelopment areas, short-term rentals, and related regulatory boundaries.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b0dc043bea9741f4a61fd75d80273e1e
- Service: https://services7.arcgis.com/FMMKUgitF67uKfgb/arcgis/rest/services/planning_p/FeatureServer
- Layer: `River Corridor` (`esriGeometryPolygon`)
- Owner: `COSAGISDivision`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
