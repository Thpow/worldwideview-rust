# Yosemite National Park - Smoke Forecast — Smoke Forecast (Yosemite)

WorldWideView Rust data-source package for `arcgis.53269dd8fa9b.l0`.

ArcGIS FeatureServer layer 'Smoke Forecast (Yosemite)' from 'Yosemite National Park - Smoke Forecast'. 24-hour AirNow smoke forecast data for a fishnet of points over Yosemite National Park. Data is pulled from NOAA's HRRR model.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=53269dd8fa9b4f7d942180f539b3b507
- Service: https://services1.arcgis.com/fBc8EJBxQRMcHlei/arcgis/rest/services/YOSE_AIR_SmokeForecast_pt/FeatureServer
- Layer: `Smoke Forecast (Yosemite)` (`esriGeometryPoint`)
- Owner: `YOSE_GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
