# TornadoData — Address Point Assessment Boundaries Intersect

WorldWideView Rust data-source package for `arcgis.8b52c2b07066.l0`.

ArcGIS FeatureServer layer 'AddressPointAssessmentBoundariesIntersect' from 'TornadoData'. Disaster response data for December 11, 2021 tornado.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8b52c2b070664539928b3665524fbfa8
- Service: https://services5.arcgis.com/o6ioDArHE4is3oSE/arcgis/rest/services/TornadoData/FeatureServer
- Layer: `AddressPointAssessmentBoundariesIntersect` (`esriGeometryPoint`)
- Owner: `quentin.walker@ky.gov`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
