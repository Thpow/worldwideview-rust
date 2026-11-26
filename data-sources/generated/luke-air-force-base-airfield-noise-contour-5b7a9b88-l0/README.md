# Luke Air Force Base Airfield — Noise Contour

WorldWideView Rust data-source package for `arcgis.5b7a9b882a27.l0`.

ArcGIS FeatureServer layer 'Noise Contour' from 'Luke Air Force Base Airfield'. This data set represents boundary information related to the Luke Air Force Base airfield. It is maintained by ASLD and is updated as needed.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=5b7a9b882a274630816d863014e68df7
- Service: https://services6.arcgis.com/clPWQMwZfdWn4MQZ/arcgis/rest/services/Map/FeatureServer
- Layer: `Noise Contour` (`esriGeometryPolyline`)
- Owner: `data_azgeo`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
