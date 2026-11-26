# GIS Layers — Polling Places

WorldWideView Rust data-source package for `arcgis.751326be6cf7.l0`.

ArcGIS FeatureServer layer 'Polling Places' from 'GIS Layers'. Public access GIS layers

- ArcGIS item: https://www.arcgis.com/home/item.html?id=751326be6cf743c8980bcd469db29ad1
- Service: https://services1.arcgis.com/Fw15y9AZK02r2ZNA/arcgis/rest/services/GIS_Layers/FeatureServer
- Layer: `Polling Places` (`esriGeometryPoint`)
- Owner: `countygis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
