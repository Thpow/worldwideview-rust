# CCCWP Basemap — Centerlines

WorldWideView Rust data-source package for `arcgis.2208d1279d5b.l0`.

ArcGIS FeatureServer layer 'Centerlines' from 'CCCWP Basemap'. Basemap layers

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2208d1279d5b44dfaddd39cfd0062da0
- Service: https://services5.arcgis.com/B57pWIfRCPwh0aXu/arcgis/rest/services/CCCWP_Basemap/FeatureServer
- Layer: `Centerlines` (`esriGeometryPolyline`)
- Owner: `cccwpadmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
