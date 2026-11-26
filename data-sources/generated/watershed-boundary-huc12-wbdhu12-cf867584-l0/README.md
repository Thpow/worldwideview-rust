# Watershed Boundary HUC12 — Wbdhu12

WorldWideView Rust data-source package for `arcgis.cf8675846932.l0`.

ArcGIS FeatureServer layer 'WBDHU12' from 'Watershed Boundary HUC12'. The Watershed Boundary Dataset (WBD) is the official set of seamless hydrologic basins in the United States. It is a companion dataset to the National Hydrology Dataset (NHD). WBD is produced and updated by the US Geological Survey (USGS) and Esri updates this layer annually. Version 2.3.1.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cf86758469324bfbaef2b06058c11dd3
- Service: https://services5.arcgis.com/7weheFjxuNkGGiZi/arcgis/rest/services/Watershed_Boundary_HUC12/FeatureServer
- Layer: `WBDHU12` (`esriGeometryPolygon`)
- Owner: `esri_environments`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
