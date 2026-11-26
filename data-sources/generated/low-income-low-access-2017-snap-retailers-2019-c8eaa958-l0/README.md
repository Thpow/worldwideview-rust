# Low Income, Low Access 2017 — SNAP Retailers 2019

WorldWideView Rust data-source package for `arcgis.c8eaa95888b4.l0`.

ArcGIS FeatureServer layer 'SNAP Retailers 2019' from 'Low Income, Low Access 2017'. Low Income, Low Access layer made with 2017 data and active SNAP retailers as of March 2019.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c8eaa95888b44c6c9614e2b14cbb6078
- Service: https://services1.arcgis.com/a7CWfuGP5ZnLYE7I/arcgis/rest/services/Mar2019_LILA_SNAP_Update/FeatureServer
- Layer: `SNAP Retailers 2019` (`esriGeometryPoint`)
- Owner: `Bill.Shroyer@wake.gov_Wake`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
