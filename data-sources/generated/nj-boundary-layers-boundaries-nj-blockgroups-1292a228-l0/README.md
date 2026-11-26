# NJ Boundary Layers — Boundaries NJ BlockGroups

WorldWideView Rust data-source package for `arcgis.1292a228c09e.l0`.

ArcGIS FeatureServer layer 'Boundaries_NJ_BlockGroups' from 'NJ Boundary Layers'. NJ State boundary layers for State, County, Municipality, Census Tract, and Block Groups with select census data.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1292a228c09e474f99937e87b99490f1
- Service: https://services7.arcgis.com/Z0rixLlManVefxqY/arcgis/rest/services/NJ_Boundary_Layers/FeatureServer
- Layer: `Boundaries_NJ_BlockGroups` (`esriGeometryPolygon`)
- Owner: `daniel.armstrong_njhealth`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
