# Golf Course EMS Map — Fairway Markers (SCC)

WorldWideView Rust data-source package for `arcgis.cd20a01219a6.l0`.

ArcGIS FeatureServer layer 'Fairway_Markers (SCC)' from 'Golf Course EMS Map_WFL1'. This map shows six different golf courses within the Stillwater EMS (Emergency Services) jurisdiction. When a emergency call is made on one of these courses you are able to find the course they are on and find the hole and click on the appropriate point related to the call which will give the emergency services a pop-up window that shows them the n

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cd20a01219a64bc8818bb5edb3dc7374
- Service: https://services3.arcgis.com/laJLcfjeTyPbQBef/arcgis/rest/services/Golf_Course_EMS_Map_WFL1/FeatureServer
- Layer: `Fairway_Markers (SCC)` (`esriGeometryPoint`)
- Owner: `zeulis9669_UWStout`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
