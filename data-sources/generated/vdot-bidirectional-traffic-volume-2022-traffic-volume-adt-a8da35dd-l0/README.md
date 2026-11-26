# VDOT Bidirectional Traffic Volume 2022 — Traffic Volume ADT

WorldWideView Rust data-source package for `arcgis.a8da35dd9ce5.l0`.

ArcGIS FeatureServer layer 'Traffic Volume ADT' from 'VDOT Bidirectional Traffic Volume 2022'. This service displays Average Daily Traffic Volume on Virginia roads. This feature service will be updated annually to display the latest official available data. Please note that traffic volume data here are bidirectional volume. The latest directional and bidirectional traffic volume data are also available in TMPD’s Pathways for Planning (P4P), 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a8da35dd9ce54993b25f64487c3717ec
- Service: https://services.arcgis.com/p5v98VHDX9Atv3l7/arcgis/rest/services/VDOTTrafficVolume/FeatureServer
- Layer: `Traffic Volume ADT` (`esriGeometryPolyline`)
- Owner: `vdot`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
