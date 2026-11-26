# EvacuationZones: EvacuationZones

WorldWideView Rust data-source package for `arcgis.af0715c0d401.l0`.

ArcGIS FeatureServer layer 'EvacuationZones' from 'EvacuationZones'. REQUIRED: A summary of the intentions with which the data set was developed.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=af0715c0d4014d989b1cb1976a582598
- Service: https://services9.arcgis.com/2A3tVMRrWJDhCctP/arcgis/rest/services/EvacuationZones/FeatureServer
- Layer: `EvacuationZones` (`esriGeometryPolygon`)
- Owner: `oem_master`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
