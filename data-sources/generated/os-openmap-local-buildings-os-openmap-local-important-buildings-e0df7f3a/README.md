# OS OpenMap Local Buildings — OS OpenMap Local Important Buildings

WorldWideView Rust data-source package for `arcgis.e0df7f3ac3a6.l0`.

ArcGIS FeatureServer layer 'OS OpenMap Local Important Buildings' from 'OS OpenMap Local Buildings'. This feature service presents the Open Map Local buildings and important buildings layers from Ordnance Survey (OS). With coverage of England, Wales, and Scotland this dataset provides a simple overview of building shape and size. Data from October 2026 provided by Ordnance Survey.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e0df7f3ac3a64e8d96f312dfc3f757b6
- Service: https://services.arcgis.com/qHLhLQrcvEnxjtPr/arcgis/rest/services/OS_OpenMap_Local_Buildings/FeatureServer
- Layer: `OS OpenMap Local Important Buildings` (`esriGeometryPolygon`)
- Owner: `EsriUKContent`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
