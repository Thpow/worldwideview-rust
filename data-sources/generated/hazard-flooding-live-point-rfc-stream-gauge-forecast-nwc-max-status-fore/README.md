# Hazard - Flooding - Live - Point - RFC Stream Gauge Forecast (NWC) — Max Status - Forecast Trend

WorldWideView Rust data-source package for `arcgis.4529eae09cb2.l0`.

ArcGIS FeatureServer layer 'Max Status - Forecast Trend' from 'Hazard - Flooding - Live - Point - RFC Stream Gauge Forecast (NWC)'. River Forecast Center (RFC) predicted stream gauge status.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4529eae09cb243b6818f68ef7f368265
- Service: https://maps.water.noaa.gov/server/rest/services/rfc/rfc_max_forecast/FeatureServer
- Layer: `Max Status - Forecast Trend` (`esriGeometryPoint`)
- Owner: `FEMA_Region9_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
