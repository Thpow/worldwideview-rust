# STALM trails and buffers — STALM trails

WorldWideView Rust data-source package for `arcgis.1a1bdda99763.l0`.

ArcGIS FeatureServer layer 'STALM_trails' from 'STALM trails and buffers'. STALM trails and buffers showing impact on elk from recreational activities. Hiking and horseback riding - 65% chance of elk flight at 500 meters (1600 feet). Mountain biking - 65% chance of elk flight at 1500 meters (4900 feet).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1a1bdda997634b19b187c3f8e8ec6716
- Service: https://services6.arcgis.com/Xtfy79A56GMM2RrJ/arcgis/rest/services/STALM_trails_and_buffers/FeatureServer
- Layer: `STALM_trails` (`esriGeometryPolyline`)
- Owner: `andrew.mcaninch`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
