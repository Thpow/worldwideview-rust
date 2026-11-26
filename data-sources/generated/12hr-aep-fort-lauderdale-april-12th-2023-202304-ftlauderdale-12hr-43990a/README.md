# 12hr AEP Fort Lauderdale April 12th 2023 — 202304 Ft Lauderdale 12hr

WorldWideView Rust data-source package for `arcgis.43990a58fdbc.l0`.

ArcGIS FeatureServer layer '202304_FtLauderdale_12hr' from '12hr AEP Fort Lauderdale April 12th 2023'. 12 Hour AEP Rainfall Analysis of April 12th, 2023 for South Florida. The extreme rainfall amounts lead to historic flash flooding across the Fort Lauderdale area.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=43990a58fdbc4904a2da59ad76e495b7
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/202304_FtLauderdale_12hr/FeatureServer
- Layer: `202304_FtLauderdale_12hr` (`esriGeometryPolyline`)
- Owner: `NWS.MFL_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
