# Air Monitoring Station Hourly Readings — Aqmesh Hrly Data W Loc

WorldWideView Rust data-source package for `arcgis.7f7293db60ed.l0`.

ArcGIS FeatureServer layer 'AqmeshHrlyDataWLoc' from 'Air Monitoring Station Hourly Readings'. AQ mesh air quality data aggregated to the hour.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7f7293db60ed4beda4d64b3c848e2a5d
- Service: https://services2.arcgis.com/rwnOSbfKSwyTBcwN/arcgis/rest/services/AqmeshHrlyDataWLoc/FeatureServer
- Layer: `AqmeshHrlyDataWLoc` (`esriGeometryPoint`)
- Owner: `gisWebService_DallasGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
