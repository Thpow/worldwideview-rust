# GIT New — Streams

WorldWideView Rust data-source package for `arcgis.64282a89e0bb.l1`.

ArcGIS FeatureServer layer 'Streams' from 'GIT_New'. GIT is aimed at providing landowners and others with information about parcels.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=64282a89e0bb45b480f8d0e122b00fba
- Service: https://services3.arcgis.com/PvkAiSMFS7cpxnJP/arcgis/rest/services/GIT_New/FeatureServer
- Layer: `Streams` (`esriGeometryPolyline`)
- Owner: `goodrichb_TiogaCountyNY`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
