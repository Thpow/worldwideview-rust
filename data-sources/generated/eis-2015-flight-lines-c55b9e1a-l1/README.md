# EIS 2015 — Flight Lines

WorldWideView Rust data-source package for `arcgis.c55b9e1a7e94.l1`.

ArcGIS FeatureServer layer 'Flight Lines' from 'EIS_2015'. Block outlines, flight lines and treatment area for 2015 EIS treatments in New Brunswick

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c55b9e1a7e944c368d0f2e0b9b2d75e9
- Service: https://services1.arcgis.com/G8KrOKySYk8tZ1dX/arcgis/rest/services/EIS2015NB/FeatureServer
- Layer: `Flight Lines` (`esriGeometryPolyline`)
- Owner: `fpl_rcampbell`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
