# Administration Boundaries — Community Board Areas

WorldWideView Rust data-source package for `arcgis.e085e15b03da.l0`.

ArcGIS FeatureServer layer 'Community Board Areas' from 'Administration_Boundaries'. TCDC Administration Boundaries

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e085e15b03da4b50860baaf563d50968
- Service: https://services5.arcgis.com/MYtLmLEStmKgdmln/arcgis/rest/services/Administration_Boundaries/FeatureServer
- Layer: `Community Board Areas` (`esriGeometryPolygon`)
- Owner: `geospatialadmin@tcdc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
