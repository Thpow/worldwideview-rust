# Potential monitoring station selection — Monitoring Selection

WorldWideView Rust data-source package for `arcgis.51909c9fd21b.l0`.

ArcGIS FeatureServer layer 'MonitoringSelection' from 'Potential monitoring station selection'. Purpose: Identify public lands that would be ideal candidates for groundwater monitoring stations. Stations would have soil moisture and water level sensors.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=51909c9fd21b4e2089a222508f6bfbf8
- Service: https://services2.arcgis.com/5I7u4SJE1vUr79JC/arcgis/rest/services/Potential_monitoring_station_selection/FeatureServer
- Layer: `MonitoringSelection` (`esriGeometryPolygon`)
- Owner: `mmitchell@ducks.org_duinc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
