# Yosemite National Park - Air Quality Sensors — Air Quality Sensors (Yosemite)

WorldWideView Rust data-source package for `arcgis.c5ff34f32413.l2`.

ArcGIS FeatureServer layer 'Air Quality Sensors (Yosemite)' from 'Yosemite National Park - Air Quality Sensors'. Air quality sensor locations for all sensors that appear on the current conditions map of the Yosemite Observer Physical Sciences Dashboard. Air Quality Sensor Data can be joined to these locations via the FEATUREID column. Includes permanent station and PurpleAir sensors.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c5ff34f324134049ae9eeff12cc952e4
- Service: https://services1.arcgis.com/fBc8EJBxQRMcHlei/arcgis/rest/services/YOSE_AIR_AirQualitySensors_pt/FeatureServer
- Layer: `Air Quality Sensors (Yosemite)` (`esriGeometryPoint`)
- Owner: `YOSE_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
