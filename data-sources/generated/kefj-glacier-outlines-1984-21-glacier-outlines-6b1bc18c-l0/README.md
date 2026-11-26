# KEFJ Glacier Outlines 1984-21 — glacier outlines

WorldWideView Rust data-source package for `arcgis.6b1bc18cfce7.l0`.

ArcGIS FeatureServer layer 'glacier_outlines' from 'KEFJ Glacier Outlines 1984-21'. Outlines of 19 maritime glaciers in KEFJ, mapped from Landsat imagery from 1984 through 2021.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6b1bc18cfce74f1e9267812d1e75dc9f
- Service: https://services1.arcgis.com/fBc8EJBxQRMcHlei/arcgis/rest/services/glacier_outlines/FeatureServer
- Layer: `glacier_outlines` (`esriGeometryPolyline`)
- Owner: `AKRO_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
