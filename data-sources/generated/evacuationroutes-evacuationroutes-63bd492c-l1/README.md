# Evacuation Routes (bts103145@bts.pinellas.gov)

WorldWideView Rust data-source package for `arcgis.63bd492c70c6.l1`.

ArcGIS FeatureServer layer 'EvacuationRoutes' from 'EvacuationRoutes'. The purpose of a regional evacuation study is to provide emergency management officials with realistic data by quantifying the major factors in hurricane evacuation decision making.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=63bd492c70c6498b88cd530c1625b61b
- Service: https://services.arcgis.com/f5HgUpxURgEzTccH/arcgis/rest/services/EvacuationRoutesBackup/FeatureServer
- Layer: `EvacuationRoutes` (`esriGeometryPolyline`)
- Owner: `bts103145@bts.pinellas.gov`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
