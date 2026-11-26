# WebEOC Road Incidents: RoadIncidents

WorldWideView Rust data-source package for `arcgis.36b7cdc610b4.l1`.

ArcGIS FeatureServer layer 'RoadIncidents' from 'WebEOC Road Incidents'. Road Incidents: Information updated every 5 min from WebEOC

- ArcGIS item: https://www.arcgis.com/home/item.html?id=36b7cdc610b4417da2e268b3613f30dd
- Service: https://services2.arcgis.com/cHGEnmsJ165IBJRM/arcgis/rest/services/WebEoc_RoadIncidents/FeatureServer
- Layer: `RoadIncidents` (`esriGeometryPoint`)
- Owner: `Mainroads`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
