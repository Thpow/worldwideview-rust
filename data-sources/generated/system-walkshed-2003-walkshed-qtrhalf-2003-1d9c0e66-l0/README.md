# System Walkshed 2003 — Walkshed QtrHalf 2003

WorldWideView Rust data-source package for `arcgis.1d9c0e666c42.l0`.

ArcGIS FeatureServer layer 'Walkshed_QtrHalf_2003' from 'System Walkshed 2003'. This is the walkable area from each Port Authority bus stop or station as of March 2020. The distance is a 5-minute walk from stops (roughly 1/4 mile) and a 10-minute walk from light rail and busway station (roughly 1/2 mile).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1d9c0e666c4246d2a094b3a5b650e80c
- Service: https://services3.arcgis.com/544gNI3xxlFIWuTc/arcgis/rest/services/Walkshed_QtrHalf_2003/FeatureServer
- Layer: `Walkshed_QtrHalf_2003` (`esriGeometryPolygon`)
- Owner: `sbuckley_prt`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
