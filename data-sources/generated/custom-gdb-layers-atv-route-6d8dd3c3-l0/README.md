# ATV Route

WorldWideView Rust data-source package for `arcgis.6d8dd3c3ca3a.l0`.

ArcGIS FeatureServer layer 'ATV Route' from 'Custom GDB Layers'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=6d8dd3c3ca3a401ba030aca986e3762c
- Service: https://services5.arcgis.com/beOfeHoZl96ztTxG/arcgis/rest/services/Custom_GDB_Layers/FeatureServer
- Layer: `ATV Route` (`esriGeometryPolyline`)
- Owner: `Reedsburg_Consultant`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
