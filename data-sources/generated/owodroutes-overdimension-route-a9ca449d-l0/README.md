# OWODRoutes — Overdimension Route

WorldWideView Rust data-source package for `arcgis.a9ca449d672d.l0`.

ArcGIS FeatureServer layer 'Overdimension Route' from 'OWODRoutes'. This data is obtained from our Asset Inventory Database and is refreshed weekly.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a9ca449d672d49d0bda71352b5c6fa64
- Service: https://services2.arcgis.com/JkPEgZJGxhSjYOo0/arcgis/rest/services/OWODRoutes/FeatureServer
- Layer: `Overdimension Route` (`esriGeometryPolyline`)
- Owner: `svcFME_ATGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
