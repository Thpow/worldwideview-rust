# Travel Sensors: travel_sensors

WorldWideView Rust data-source package for `arcgis.9776d3e894a7.l0`.

ArcGIS FeatureServer layer 'travel_sensors' from 'Travel Sensors'. Point layer identifying the location and basic attributes of Travel Sensors in Austin, TX.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=9776d3e894a74521a7f63443f7becc7c
- Service: https://services.arcgis.com/0L95CJ0VTaxqcmED/arcgis/rest/services/travel_sensors/FeatureServer
- Layer: `travel_sensors` (`esriGeometryPoint`)
- Owner: `ATD_Publisher_Scripts`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
