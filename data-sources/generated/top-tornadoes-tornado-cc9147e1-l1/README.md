# TOP Tornadoes — Tornado

WorldWideView Rust data-source package for `arcgis.cc9147e10248.l1`.

ArcGIS FeatureServer layer 'Tornado' from 'TOP Tornadoes'. Tornadoes within the Topeka CWA. 1950-2026.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cc9147e102484cd98292747cd944bfb8
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/TOP_Tornadoes/FeatureServer
- Layer: `Tornado` (`esriGeometryPoint`)
- Owner: `daniel.reese_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
